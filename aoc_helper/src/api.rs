//! Talking to adventofcode.com. There's no official API apart from the private
//! leaderboard JSON, so submissions and puzzle pages are parsed from HTML.
//!
//! Following the AoC automation guidelines: inputs are cached and never re-downloaded,
//! requests are spaced out, puzzles aren't fetched before they unlock, the leaderboard
//! is fetched at most every 15 minutes, and the User-Agent comes from config.toml.

use std::path::Path;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use ureq::Agent;

use crate::config::Config;

const MIN_GAP: Duration = Duration::from_millis(1500);

/// In `user_agent`, this is replaced with `USER_EMAIL` from aoc_helper/.env.
pub const EMAIL_PLACEHOLDER: &str = "{x@y.tld}";

pub struct Client {
    agent: Agent,
    session: Option<String>,
    /// why no requests may be made at all (API disabled, User-Agent incomplete)
    blocked: Option<String>,
    disabled: bool,
    last_request: Option<Instant>,
}

pub enum Submission {
    Correct,
    Wrong { hint: Option<String> },
    TooSoon { wait: String },
    AlreadySolved,
    Unknown(String),
}

/// What a puzzle page tells us about your progress on that day.
pub struct PuzzlePage {
    /// accepted answers, in part order ("Your puzzle answer was ...")
    pub answers: Vec<String>,
    /// stars earned, from the "... of this puzzle (is/are) complete!" message. Needed on
    /// the final day, whose free second star has no answer paragraph.
    pub stars: Option<u8>,
}

impl Client {
    pub fn new(cfg: &Config, helper_dir: &Path) -> Client {
        let dotenv = DotEnv::load(helper_dir);
        let session = dotenv.get("AOC_SESSION").and_then(|s| clean_session(&s));
        let (ua, ua_problem) =
            match user_agent(&cfg.user_agent, dotenv.get("USER_EMAIL").as_deref()) {
                Ok(ua) => (ua, None),
                Err(problem) => (DEFAULT_UA.to_owned(), Some(problem)),
            };
        let blocked = if cfg.disable_api {
            Some(
                "the AoC API is turned off (disable_api = true in aoc_helper/config.toml)"
                    .to_owned(),
            )
        } else {
            ua_problem
        };
        let config = Agent::config_builder()
            .user_agent(ua)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        Client {
            agent: Agent::new_with_config(config),
            session,
            blocked,
            disabled: cfg.disable_api,
            last_request: None,
        }
    }

    /// Whether to try AoC requests on our own initiative (auto-downloads, offers to submit).
    /// Problems like a missing USER_EMAIL still show up as an error once a request is made.
    pub fn available(&self) -> bool {
        !self.disabled && self.session.is_some()
    }

    /// Everything a request needs is in place, or why not.
    pub fn check(&self) -> Result<()> {
        if let Some(problem) = &self.blocked {
            bail!("{problem}");
        }
        self.session()?;
        Ok(())
    }

    fn session(&self) -> Result<&str> {
        if let Some(problem) = &self.blocked {
            bail!("{problem}");
        }
        self.session.as_deref().ok_or_else(|| {
            anyhow!("no AoC session cookie: copy aoc_helper/.env.example to aoc_helper/.env and fill in AOC_SESSION")
        })
    }

    fn pace(&mut self) {
        if let Some(last) = self.last_request {
            let since = last.elapsed();
            if since < MIN_GAP {
                thread::sleep(MIN_GAP - since);
            }
        }
        self.last_request = Some(Instant::now());
    }

    fn get(&mut self, url: &str) -> Result<(u16, String)> {
        let cookie = format!("session={}", self.session()?);
        self.pace();
        let mut resp = self
            .agent
            .get(url)
            .header("Cookie", &cookie)
            .call()
            .with_context(|| format!("GET {url}"))?;
        let status = resp.status().as_u16();
        let body = resp
            .body_mut()
            .read_to_string()
            .with_context(|| format!("reading {url}"))?;
        Ok((status, body))
    }

    pub fn fetch_input(&mut self, cfg: &Config, day: u8) -> Result<String> {
        let url = cfg.input_url(day);
        let (status, body) = self.get(&url)?;
        match status {
            200 => Ok(strip_final_newline(body)),
            400 | 500 => bail!(
                "AoC rejected the session cookie (HTTP {status}); it may have expired, so grab a fresh one"
            ),
            404 => bail!("{url} doesn't exist (yet?)"),
            s => bail!("HTTP {s} from {url}: {}", body.trim()),
        }
    }

    pub fn fetch_puzzle(&mut self, cfg: &Config, day: u8) -> Result<PuzzlePage> {
        let url = cfg.puzzle_url(day);
        let (status, body) = self.get(&url)?;
        if status != 200 {
            bail!("HTTP {status} from {url}");
        }
        if !body.contains("[Log Out]")
            && !body.contains("/auth/logout")
            && body.contains("/auth/login")
        {
            bail!("AoC doesn't think you're logged in; the session cookie may have expired");
        }
        static RE: OnceLock<Regex> = OnceLock::new();
        let re =
            RE.get_or_init(|| Regex::new(r"Your puzzle answer was <code>([^<]*)</code>").unwrap());
        let answers = re.captures_iter(&body).map(|c| unescape(&c[1])).collect();
        let stars = if body.contains("Both parts of this puzzle are complete") {
            Some(2)
        } else if body.contains("The first half of this puzzle is complete") {
            Some(1)
        } else {
            None
        };
        Ok(PuzzlePage { answers, stars })
    }

    pub fn submit(&mut self, cfg: &Config, day: u8, part: u8, answer: &str) -> Result<Submission> {
        let url = cfg.answer_url(day);
        let cookie = format!("session={}", self.session()?);
        self.pace();
        let level = part.to_string();
        let mut resp = self
            .agent
            .post(&url)
            .header("Cookie", &cookie)
            .send_form([("level", level.as_str()), ("answer", answer)])
            .with_context(|| format!("POST {url}"))?;
        let status = resp.status().as_u16();
        let body = resp.body_mut().read_to_string()?;
        if status != 200 {
            bail!("HTTP {status} from {url}");
        }
        Ok(parse_submission(&body))
    }

    pub fn fetch_leaderboard(&mut self, cfg: &Config) -> Result<serde_json::Value> {
        let url = cfg.leaderboard_url();
        let (status, body) = self.get(&url)?;
        if status != 200 {
            bail!("HTTP {status} from {url}");
        }
        serde_json::from_str(&body)
            .with_context(|| format!("{url} didn't return JSON (is the leaderboard id right?)"))
    }
}

/// AoC ends every input with a newline after its last line. Remove just that one, so the
/// input is exactly what the puzzle gives, and any blank lines that belong to the input
/// itself are kept.
fn strip_final_newline(mut input: String) -> String {
    if input.ends_with('\n') {
        input.pop();
        if input.ends_with('\r') {
            input.pop();
        }
    }
    input
}

fn parse_submission(html: &str) -> Submission {
    let text = article_text(html);
    let lower = text.to_lowercase();
    // the final day's free star answers with a "finished every puzzle" message instead
    if lower.contains("that's the right answer") || lower.contains("you've finished every puzzle") {
        Submission::Correct
    } else if lower.contains("that's not the right answer") {
        let hint = if lower.contains("too high") {
            Some("too high".to_owned())
        } else if lower.contains("too low") {
            Some("too low".to_owned())
        } else {
            None
        };
        Submission::Wrong { hint }
    } else if lower.contains("you gave an answer too recently") {
        static RE: OnceLock<Regex> = OnceLock::new();
        let re = RE.get_or_init(|| Regex::new(r"(?i)you have ([^.]*?) left to wait").unwrap());
        let wait = re
            .captures(&text)
            .map(|c| c[1].to_owned())
            .unwrap_or_else(|| "a little while".into());
        Submission::TooSoon { wait }
    } else if lower.contains("you don't seem to be solving the right level") {
        Submission::AlreadySolved
    } else {
        Submission::Unknown(text)
    }
}

/// The text of the first <article>, without tags.
fn article_text(html: &str) -> String {
    static ART: OnceLock<Regex> = OnceLock::new();
    static TAG: OnceLock<Regex> = OnceLock::new();
    let art = ART.get_or_init(|| Regex::new(r"(?s)<article[^>]*>(.*?)</article>").unwrap());
    let tag = TAG.get_or_init(|| Regex::new(r"<[^>]+>").unwrap());
    let inner = art
        .captures(html)
        .map(|c| c[1].to_owned())
        .unwrap_or_else(|| html.to_owned());
    let text = unescape(&tag.replace_all(&inner, ""));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

const DEFAULT_UA: &str = concat!("aoc_helper/", env!("CARGO_PKG_VERSION"));

/// aoc_helper/.env, with real environment variables taking priority.
struct DotEnv(Vec<(String, String)>);

impl DotEnv {
    fn load(helper_dir: &Path) -> DotEnv {
        let vars = fs::read_to_string(helper_dir.join(".env"))
            .map(|text| {
                dotenvy::from_read_iter(text.as_bytes())
                    .filter_map(|r| r.ok())
                    .collect()
            })
            .unwrap_or_default();
        DotEnv(vars)
    }

    fn get(&self, key: &str) -> Option<String> {
        let non_empty = |s: &String| !s.trim().is_empty();
        env::var(key).ok().filter(non_empty).or_else(|| {
            self.0
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
                .filter(non_empty)
        })
    }
}

/// The User-Agent from config.toml, with `{x@y.tld}` replaced by USER_EMAIL.
fn user_agent(template: &str, email: Option<&str>) -> std::result::Result<String, String> {
    let template = template.trim();
    if template.is_empty() {
        return Ok(DEFAULT_UA.to_owned());
    }
    if !template.contains(EMAIL_PLACEHOLDER) {
        return Ok(template.to_owned());
    }
    let email = email.map(str::trim).unwrap_or("");
    if email.is_empty() {
        return Err(format!(
            "set USER_EMAIL in aoc_helper/.env: it fills in {EMAIL_PLACEHOLDER} in user_agent \
             (AoC asks automated tools to include a way to contact you)"
        ));
    }
    // it goes in a header, so no spaces or control characters (e.g. newlines)
    if !email.contains('@') || email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("USER_EMAIL in aoc_helper/.env doesn't look like an email address".to_owned());
    }
    Ok(template.replace(EMAIL_PLACEHOLDER, email))
}

/// Accept `abc`, `session=abc`, or a whole pasted cookie header.
fn clean_session(raw: &str) -> Option<String> {
    let raw = raw.trim().trim_matches(['"', '\'']);
    let value = raw
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("session="))
        .unwrap_or(raw)
        .trim();
    (!value.is_empty() && !value.contains('=')).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_agents() {
        let t = "github.com/me/aoc26, used by {x@y.tld}";
        assert_eq!(
            user_agent(t, Some("a@b.c")).unwrap(),
            "github.com/me/aoc26, used by a@b.c"
        );
        assert_eq!(
            user_agent(t, Some(" a@b.c ")).unwrap(),
            "github.com/me/aoc26, used by a@b.c"
        );
        assert!(user_agent(t, None).unwrap_err().contains("USER_EMAIL"));
        assert!(user_agent(t, Some("")).is_err());
        assert!(user_agent(t, Some("not-an-email")).is_err());
        assert!(user_agent(t, Some("a@b.c\r\nX-Evil: 1")).is_err());
        assert_eq!(
            user_agent("no placeholder", None).unwrap(),
            "no placeholder"
        );
        assert_eq!(user_agent("", None).unwrap(), DEFAULT_UA);
    }

    #[test]
    fn final_newline() {
        let strip = |s: &str| strip_final_newline(s.to_owned());
        assert_eq!(strip("1 2\n3 4\n"), "1 2\n3 4");
        assert_eq!(strip("1 2\n3 4\n\n"), "1 2\n3 4\n"); // a trailing blank line in the input stays
        assert_eq!(strip("1 2\r\n"), "1 2");
        assert_eq!(strip("1 2"), "1 2");
        assert_eq!(strip("\n"), "");
        assert_eq!(strip(""), "");
    }

    #[test]
    fn sessions() {
        assert_eq!(clean_session("abc123").as_deref(), Some("abc123"));
        assert_eq!(clean_session("session=abc123").as_deref(), Some("abc123"));
        assert_eq!(
            clean_session("_ga=GA1.2.3; session=abc123").as_deref(),
            Some("abc123")
        );
        assert_eq!(clean_session(" \"abc\" ").as_deref(), Some("abc"));
        assert_eq!(clean_session(""), None);
        assert_eq!(clean_session("_ga=x"), None);
    }

    #[test]
    fn submissions() {
        let page = |s: &str| format!("<html><main><article><p>{s}</p></article></main></html>");
        assert!(matches!(
            parse_submission(&page(
                "That's the right answer! You are one gold star closer."
            )),
            Submission::Correct
        ));
        match parse_submission(&page(
            "That's not the right answer; your answer is too high. If you're stuck...",
        )) {
            Submission::Wrong { hint } => assert_eq!(hint.as_deref(), Some("too high")),
            _ => panic!(),
        }
        match parse_submission(&page(
            "You gave an answer too recently; you have to wait after submitting an answer before trying again.  You have 34s left to wait.",
        )) {
            Submission::TooSoon { wait } => assert_eq!(wait, "34s"),
            _ => panic!(),
        }
        assert!(matches!(
            parse_submission(&page(
                "Congratulations! You've finished every puzzle in Advent of Code 2025!"
            )),
            Submission::Correct
        ));
        assert!(matches!(
            parse_submission(&page(
                "You don't seem to be solving the right level.  Did you already complete it?"
            )),
            Submission::AlreadySolved
        ));
    }
}

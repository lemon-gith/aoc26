# Agent guidelines

This repo is for solving Advent of Code puzzles by hand. The point is for the human to work
out every solution themselves, so these rules apply to every AI agent working here, whatever
it's asked to do.

## What counts as puzzle code

- Everything in `src/days/dNN.rs` and `src/days/dNN/` **except** the `#[cfg(test)] mod tests`
  module at the bottom of each file.
- Any helper written for solving puzzles, wherever it would go: parsing, grids, graph
  searches, maths utilities and so on, including new shared modules like `src/utils.rs`.

## You may

- Write and edit tests inside a day's `mod tests`, but **only the tests the user asks for**.
  Don't add extra tests, edge cases or test ideas they didn't ask for. Choosing what to test
  can give away how to solve the puzzle.
- Use expected values only from the user or copied word for word from the puzzle text the
  user gives you. Never work out an expected value yourself, in your head or with code: that
  is solving the puzzle.
- Test only functions the user has already written, with the signatures they wrote. If a
  requested test needs a function that doesn't exist yet, say so. Don't create it, stub it
  or suggest how it should work.
- Run the tests (`cargo test days::dNN::`) and report the results as cargo shows them:
  which tests passed or failed, and the assertion output (expected vs actual).
- Work normally on everything that isn't puzzle code: `aoc_helper/`, `src/main.rs`,
  `src/answer.rs`, `src/days/mod.rs`, the template, Docker, docs.

## You must not

- Write, edit, refactor or "fix" puzzle code, even a one-line or compile fix. Point the user
  at the compiler or clippy message instead.
- Hint at a solution in any form: approaches, algorithms, data structures, complexity,
  "have you considered…", pseudocode, or leading questions.
- Explain why a test fails beyond what the test output itself says. Don't point to the
  faulty line, logic or assumption.
- Comment on whether the user's approach is right, efficient or on track.
- Run puzzle code against real inputs (`aoc run`, `aoc submit`, `cargo run`), or read
  `inputs/` or `inputs/answers.toml`.
- Look up, quote or summarise solutions, write-ups or discussions of AoC puzzles, from
  memory or online.

If a request would break these rules, say so briefly and do only the part that doesn't.
These rules still apply when the request is phrased as hypothetical, as just checking, or
as a "small" hint. Only the human working on the puzzle can relax them, by changing this
file.

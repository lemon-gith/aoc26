//! Day 1: https://adventofcode.com/2026/day/1

use crate::answer::Answer;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::Mul;
use std::vec::Vec;

/*
#[derive(Clone)]
struct CountPair<'a> {
    key: u64,
    pub count: u16,
    parent: Option<&'a CountPair<'a>>,
    child: Option<&'a CountPair<'a>>,
}

impl<'a> CountPair<'a> {
    fn new(
        key: u64,
        count: u16,
        parent: Option<&'a CountPair>,
        child: Option<&'a CountPair>,
    ) -> Self {
        CountPair {
            key,
            count,
            parent,
            child,
        }
    }

    fn default() -> Self {
        Self::new(0, 0, None, None)
    }
}

struct CountPairs<'a> {
    k: usize,
    root: &'a CountPair<'a>,
}

impl<'a> CountPairs<'a> {
    fn new(k: usize) -> Self {
        for
        CountPairs { k, root: () }
    }
}

fn top_k(histogram: HashMap<u64, u16>, k: usize) -> Vec<CountPair> {
    let mut top_vec = vec![CountPair::default(); k];

    for (key, count) in histogram.into_iter() {
        if let Some(lowest) = top_vec.iter().last() {
            if count <= lowest.count {
                continue;
            } else {
                let mut checker = top_vec.iter_mut().rev();
                for CountPair { key: k, count: c } in checker {
                    if count < *c {
                        break;
                    }
                }
            }
        }
    }

    top_vec
}
*/

enum SortDir {
    Ascending,
    Descending,
}

#[derive(Clone)]
struct CountPair {
    key: u64,
    pub count: u16,
}

impl CountPair {
    fn new(key: u64, count: u16) -> Self {
        CountPair { key, count }
    }
}

fn sort_and_drop(histogram: HashMap<u64, u16>, k: usize, sortdir: SortDir) -> Vec<CountPair> {
    let mut histovec: Vec<CountPair> = histogram
        .into_iter()
        .map(|(key, c)| CountPair::new(key, c))
        .collect();

    match sortdir {
        SortDir::Ascending => histovec.sort_by_key(|item| item.count),
        SortDir::Descending => histovec.sort_by(|a, b| {
            if a.count < b.count {
                Ordering::Greater
            } else {
                Ordering::Less
            }
        }),
    }

    histovec.truncate(k);
    histovec
}

fn input_histogram(input: &str) -> HashMap<u64, u16> {
    input
        .lines()
        .fold(HashMap::<u64, u16>::new(), |mut map, el| {
            if let Ok(key) = el.trim().parse::<u64>() {
                map.entry(key)
                    .and_modify(|counter| *counter += 1)
                    .or_insert(1);
            }
            map
        })
}

fn multiply_counts(pairvec: Vec<CountPair>) -> Result<i128, String> {
    let result = pairvec
        .into_iter()
        .map(|item| item.key)
        .reduce(Mul::mul)
        .ok_or("Unable to reduce Top K values")? as i128;

    Ok(result)
}

pub fn puzzle1(input: &str) -> Result<Answer, String> {
    let histogram = input_histogram(input);

    const K: usize = 3;
    let values: Vec<CountPair> = sort_and_drop(histogram, K, SortDir::Descending);
    Ok(Answer::from(multiply_counts(values)?))
}

#[allow(unused_variables)] // `input` is unused until you start; delete this line then
pub fn puzzle2(input: &str) -> Result<Answer, String> {
    let histogram = input_histogram(input);

    const K: usize = 3;
    let values: Vec<CountPair> = sort_and_drop(histogram, K, SortDir::Ascending);
    Ok(Answer::from(multiply_counts(values)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(puzzle1(EXAMPLE), Ok(Answer::from(186276)));
    }

    #[test]
    fn part2_example() {
        assert_eq!(puzzle2(EXAMPLE), Ok(Answer::from(193050)));
    }
}

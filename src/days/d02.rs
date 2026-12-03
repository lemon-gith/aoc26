//! Day 2: https://adventofcode.com/2026/day/2

use crate::answer::Answer;
use std::char;
use std::collections::HashMap;
use std::convert::From;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[repr(isize)]
enum Colours {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Colours {
    fn prev(&mut self) {
        *self = match *self {
            Colours::Red => Colours::Violet,
            Colours::Orange => Colours::Red,
            Colours::Yellow => Colours::Orange,
            Colours::Green => Colours::Yellow,
            Colours::Blue => Colours::Green,
            Colours::Violet => Colours::Blue,
        }
    }
}

impl From<Colours> for isize {
    fn from(col: Colours) -> isize {
        col as isize
    }
}

impl TryFrom<isize> for Colours {
    type Error = isize;

    fn try_from(val: isize) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(Colours::Red),
            1 => Ok(Colours::Orange),
            2 => Ok(Colours::Yellow),
            3 => Ok(Colours::Green),
            4 => Ok(Colours::Blue),
            5 => Ok(Colours::Violet),
            x => Err(x),
        }
    }
}

impl From<Colours> for char {
    fn from(col: Colours) -> char {
        match col {
            Colours::Red => 'r',
            Colours::Orange => 'o',
            Colours::Yellow => 'y',
            Colours::Green => 'g',
            Colours::Blue => 'b',
            Colours::Violet => 'v',
        }
    }
}

impl TryFrom<char> for Colours {
    type Error = char;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'r' => Ok(Colours::Red),
            'o' => Ok(Colours::Orange),
            'y' => Ok(Colours::Yellow),
            'g' => Ok(Colours::Green),
            'b' => Ok(Colours::Blue),
            'v' => Ok(Colours::Violet),
            x => Err(x),
        }
    }
}

pub fn puzzle1(input: &str) -> Result<Answer, String> {
    let mut distance: isize = 0;
    let mut cursor: isize = 0;
    for ch in input.chars() {
        let target = Colours::try_from(ch)?;
        let intarget = isize::from(target);
        if intarget > cursor {
            distance += intarget - cursor;
        } else {
            distance += (6 - cursor) + intarget;
        }
        cursor = intarget;
    }
    Ok(Answer::from(distance))
}

fn char_histogram(input: &str) -> HashMap<char, u16> {
    input
        .chars()
        .fold(HashMap::<char, u16>::new(), |mut map, el| {
            map.entry(el)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
            map
        })
}

pub fn puzzle2(input: &str) -> Result<Answer, String> {
    let histogram: HashMap<Colours, u16> = char_histogram(input)
        .into_iter()
        .map(|(k, c)| (Colours::try_from(k).unwrap(), c))
        .collect();

    let mut program: Vec<char> = vec![];
    let mut current = Colours::Red;
    while {
        if let Some(val) = histogram.get(&current) {
            program.extend(vec![char::from(current); *val as usize]);
        }
        current.prev();
        current != Colours::Red
    } {}

    // TODO: use the numbers you have, instead of creating `program` and calling puzzle1...
    puzzle1(&program.into_iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "obbvb";
    const EXAMPLE2: &str = "roygbv";
    const EXAMPLE3: &str = "vbgyor";
    const EXAMPLE4: &str = "vvvvvv";

    const EXAMPLE5: &str = "rybryb";
    const EXAMPLE6: &str = "vrvbvg";
    const EXAMPLE7: &str = "groovyyoyo";
    const EXAMPLE8: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example1() {
        assert_eq!(puzzle1(EXAMPLE1), Ok(Answer::from(16)));
    }
    #[test]
    fn part1_example2() {
        assert_eq!(puzzle1(EXAMPLE2), Ok(Answer::from(11)));
    }
    #[test]
    fn part1_example3() {
        assert_eq!(puzzle1(EXAMPLE3), Ok(Answer::from(30)));
    }
    #[test]
    fn part1_example4() {
        assert_eq!(puzzle1(EXAMPLE4), Ok(Answer::from(35)));
    }

    #[test]
    fn part2_example1() {
        assert_eq!(puzzle2(EXAMPLE5), Ok(Answer::from(32)));
    }
    #[test]
    fn part2_example2() {
        assert_eq!(puzzle2(EXAMPLE6), Ok(Answer::from(33)));
    }
    #[test]
    fn part2_example3() {
        assert_eq!(puzzle2(EXAMPLE7), Ok(Answer::from(55)));
    }
    #[test]
    fn part2_example4() {
        assert_eq!(puzzle2(EXAMPLE8), Ok(Answer::from(103)));
    }
}

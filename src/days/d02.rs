//! Day 2: https://adventofcode.com/2026/day/2

use crate::answer::Answer;
use std::char;
use std::convert::From;

#[derive(Clone)]
#[repr(isize)]
enum Colours {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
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
        let intarget = isize::from(target.clone());
        if intarget > cursor {
            distance += intarget - cursor;
        } else {
            distance += (6 - cursor) + intarget;
        }
        cursor = intarget;
    }
    Ok(Answer::from(distance))
}

#[allow(unused_variables)] // `input` is unused until you start; delete this line then
pub fn puzzle2(input: &str) -> Result<Answer, String> {
    Ok(Answer::Unsolved)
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
        assert_eq!(puzzle1(EXAMPLE5), Ok(Answer::from(32)));
    }
    #[test]
    fn part2_example2() {
        assert_eq!(puzzle1(EXAMPLE6), Ok(Answer::from(33)));
    }
    #[test]
    fn part2_example3() {
        assert_eq!(puzzle1(EXAMPLE7), Ok(Answer::from(55)));
    }
    #[test]
    fn part2_example4() {
        assert_eq!(puzzle1(EXAMPLE8), Ok(Answer::from(103)));
    }
}

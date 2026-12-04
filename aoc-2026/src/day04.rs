use aoc_runner_derive::{aoc, aoc_generator};
use enum_cycling_derive::EnumCycle;
use itertools::Itertools;
use strum_macros::{Display, EnumIter};

#[derive(Debug, EnumIter, Display, EnumCycle, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum BarcodeBar {
    #[strum(to_string = "r")]
    Red,
    #[strum(to_string = "o")]
    Orange,
    #[strum(to_string = "y")]
    Yellow,
    #[strum(to_string = "g")]
    Green,
    #[strum(to_string = "b")]
    Blue,
    #[strum(to_string = "v")]
    Violet,
    #[strum(to_string = "?")]
    Unknown,
}
impl From<char> for BarcodeBar {
    fn from(value: char) -> Self {
        match value {
            'r' => BarcodeBar::Red,
            'o' => BarcodeBar::Orange,
            'y' => BarcodeBar::Yellow,
            'g' => BarcodeBar::Green,
            'b' => BarcodeBar::Blue,
            'v' => BarcodeBar::Violet,
            '?' => BarcodeBar::Unknown,
            _ => panic!("Invalid bar colour"),
        }
    }
}
#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<Vec<BarcodeBar>> {
    input
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| BarcodeBar::from(c))
                .collect_vec()
        })
        .collect_vec()
}

fn process_sub(sub: &[BarcodeBar], barcode: &[BarcodeBar], len: usize) -> bool {
    let mut sub = sub.to_owned();
    // println!("{}", len);
    for group in barcode.chunks(len) {
        for (idx, c) in group.iter().enumerate() {
            if matches!(c, BarcodeBar::Unknown) {
                continue;
            }

            let mut sc = sub[idx];
            // println!("{sc} {c}");
            if matches!(sc, BarcodeBar::Unknown) && matches!(c, BarcodeBar::Unknown) {
                continue;
            }

            if matches!(sc, BarcodeBar::Unknown) && !matches!(c, BarcodeBar::Unknown) {
                // shouldn't need to worry about rechecking the past as the would all be invalid anyway
                sub[idx] = *c;
                sc = *c;
                // println!("{sc} {c} (r)");
            }

            if sc == *c {
                continue;
            }
            // println!("{sub} - {barcode}");
            return false;
        }
    }
    // println!("{sub} - {barcode}");
    true
}

fn fast_process(barcode: &[BarcodeBar]) -> usize {
    for pattern_len in 1..barcode.len() {
        // println!("{pattern_len}");
        if process_sub(&barcode[0..pattern_len], barcode, pattern_len) {
            return pattern_len;
        }
    }

    barcode.len()
}

#[aoc(day4, part1)]
fn part1(input: &[Vec<BarcodeBar>]) -> usize {
    input.iter().map(|barcode| fast_process(barcode)).sum()
}

#[aoc(day4, part2)]
fn part2(input: &[Vec<BarcodeBar>]) -> usize {
    fast_process(&input.iter().map(|b| b.to_owned()).flatten().collect_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            )),
            16
        );
    }

    #[test]
    fn part1_mini_example() {
        assert_eq!(part1(&parse("rgbrgbrgbr")), 3);
    }
    #[test]
    fn part1_mini_example2() {
        assert_eq!(part1(&parse("v??g?")), 2);
    }
    #[test]
    fn part1_mini_example3() {
        assert_eq!(part1(&parse("r?vb??og")), 8);
    }
    #[test]
    fn part1_mini_example4() {
        assert_eq!(part1(&parse("????gr")), 2);
    }
    #[test]
    fn part1_mini_example5() {
        assert_eq!(part1(&parse("??")), 1);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}

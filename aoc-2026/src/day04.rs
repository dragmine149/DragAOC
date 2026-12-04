use aoc_runner_derive::{aoc, aoc_generator};
use enum_cycling::EnumCycle;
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

const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<String> {
    input
        .lines()
        .map(|line| line.trim().to_string())
        .collect_vec()
    // input
    //     .lines()
    //     .map(|line| {
    //         // line.trim()
    //         //     .chars()
    //         //     .map(|c| match c {
    //         //         'r' => BarcodeBar::Red,
    //         //         'o' => BarcodeBar::Orange,
    //         //         'y' => BarcodeBar::Yellow,
    //         //         'g' => BarcodeBar::Green,
    //         //         'b' => BarcodeBar::Blue,
    //         //         'v' => BarcodeBar::Violet,
    //         //         '?' => BarcodeBar::Unknown,
    //         //         _ => panic!("Invalid bar colour"),
    //         //     })
    //         //     .collect_vec()
    //     })
    //     .collect_vec()
}

fn test_string(new_string: &String, test_string: &String) -> bool {
    // println!("{new_string} - {test_string}");
    if new_string.len() != test_string.len() {
        panic!(
            "Invalid lengths! {} != {}",
            new_string.len(),
            test_string.len()
        );
    }

    for (idx, char) in test_string.chars().enumerate() {
        let new_char = new_string.chars().nth(idx).unwrap();
        // println!("{char}, {new_char}");
        if char == '?' {
            continue;
        }
        if char == new_char {
            continue;
        }
        return false;
    }
    true
}

fn process(questions: &mut Vec<BarcodeBar>, pos: usize) {
    let q = questions.get_mut(pos).unwrap();
    *q = q.down();
    if matches!(*q, BarcodeBar::Unknown) {
        *q = q.down();
        if pos > 0 {
            process(questions, pos - 1);
        }
    }
}

fn process_questions(sub: &str, barcode: &String) -> bool {
    let mut questions = sub
        .chars()
        .filter(|c| *c == '?')
        .map(|_| BarcodeBar::Red)
        .collect_vec();
    if questions.is_empty() {
        return false;
    }
    let question_idx = sub
        .chars()
        .enumerate()
        .filter(|c| c.1 == '?')
        .map(|c| c.0)
        .collect_vec();

    // println!("{questions:?}");

    let len = questions.len() - 1;
    loop {
        let mut new_sub = sub.to_string();
        for (qidx, qpos) in question_idx.iter().enumerate() {
            new_sub.replace_range(qpos..&(qpos + 1), &questions.get(qidx).unwrap().to_string());
        }
        let mut new_test = new_sub.repeat(barcode.len());
        new_test.truncate(barcode.len());

        if test_string(&new_test, barcode) {
            // println!("{new_test}, {barcode}");
            return true;
        }

        process(&mut questions, len);
        // println!("{questions:?}");
        if questions.iter().all(|q| matches!(q, BarcodeBar::Red)) {
            break;
        }
    }
    false
    // panic!("invalid solution");
}

fn process_barcode(barcode: &String) -> usize {
    for len in 1..=barcode.len() {
        // println!("------");
        // println!("len: {len}");
        let sub = &barcode[0..len];
        if process_questions(sub, barcode) {
            return len;
        }

        let mut test = sub.repeat(barcode.len());
        test.truncate(barcode.len());
        if test_string(&test, barcode) {
            return len;
        }
    }
    0
    // panic!("Should have found a solution! Issue: {barcode}");
}

fn process_sub(sub: &str, barcode: &String, len: usize) -> bool {
    let mut sub = sub.to_string();
    // println!("{}", len);
    for group in &barcode.chars().chunks(len) {
        for (idx, c) in group.enumerate() {
            if c == '?' {
                continue;
            }

            let mut sc = sub.chars().nth(idx).unwrap();
            // println!("{sc} {c}");
            if sc == '?' && c == '?' {
                continue;
            }

            if sc == '?' && c != '?' {
                // shouldn't need to worry about rechecking the past as the would all be invalid anyway
                sub.replace_range(idx..(idx + 1), &c.to_string());
                sc = sub.chars().nth(idx).unwrap();
                // println!("{sc} {c} (r)");
            }

            if sc == c {
                continue;
            }
            // println!("{sub} - {barcode}");
            return false;
        }
    }
    // println!("{sub} - {barcode}");
    true
}

fn fast_process(barcode: &String) -> usize {
    for pattern_len in 1..barcode.len() {
        // println!("{pattern_len}");
        if process_sub(&barcode[0..pattern_len], barcode, pattern_len) {
            return pattern_len;
        }
    }

    barcode.len()
}

#[aoc(day4, part1)]
fn part1(input: &[String]) -> usize {
    input.iter().map(|barcode| fast_process(barcode)).sum()
}

#[aoc(day4, part2)]
fn part2(input: &[String]) -> usize {
    fast_process(&input.join(""))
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

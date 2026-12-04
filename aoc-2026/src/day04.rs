use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

enum BarcodeBar {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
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
    println!("{new_string} - {test_string}");
    if new_string.len() != test_string.len() {
        panic!(
            "Invalid lengths! {} != {}",
            new_string.len(),
            test_string.len()
        );
    }

    for (idx, char) in test_string.chars().enumerate() {
        if char == '?' {
            continue;
        }
        if char == new_string.chars().nth(idx).unwrap() {
            continue;
        }
        return false;
    }
    true
}

fn questions(sub: &str, len: usize, barcode: &String) -> Option<usize> {
    let mut new_sub = sub.to_string();
    let questions = sub
        .chars()
        .enumerate()
        .filter(|c| c.1 == '?')
        .map(|c| c.0)
        .collect_vec();

    if questions.len() == 0 {
        return None;
    }
    "".chars().next().unwrap()

    for colour in COLOURS {
        for idx in &questions {
            new_sub.replace_range(idx..&(idx + 1), &colour.to_string());
            for idx2 in &questions {
                if idx2 == idx {
                    continue;
                }
                for colour in COLOURS {
                    new_sub.replace_range(idx2..&(idx2 + 1), &colour.to_string());
                    println!("{new_sub}")
                }
            }
        }
    }
    println!("---");

    for idx in &questions {
        for colour in COLOURS {
            new_sub.replace_range(idx..&(idx + 1), &colour.to_string());
            println!("{new_sub}")
        }
    }
    // panic!("e");

    for (qidx, _) in sub.chars().enumerate().filter(|c| c.1 == '?') {
        for colour in COLOURS {
            new_sub.replace_range(qidx..(qidx + 1), &colour.to_string());
            let mut test = new_sub.repeat(len);
            println!("colour test: {new_sub} - {test}");
            test.truncate(len);
            if test_string(&test, barcode) {
                return Some(new_sub.len());
            }
        }
    }

    None
}

#[aoc(day4, part1)]
fn part1(input: &[String]) -> usize {
    input
        .iter()
        .map(|barcode| {
            for len in 1..barcode.len() {
                println!("------");
                println!("len: {len}");
                let sub = &barcode[0..len];
                if let Some(answer) = questions(sub, barcode.len(), barcode) {
                    return answer;
                }

                let mut test = sub.repeat(barcode.len());
                test.truncate(barcode.len());
                if test_string(&test, barcode) {
                    return len;
                }
            }
            panic!("Should have found a solution! Issue: {barcode}");
        })
        .sum()
}

// #[aoc(day4, part2)]
// fn part2(input: &[Vec<BarcodeBar>]) -> String {
//     todo!()
// }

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

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}

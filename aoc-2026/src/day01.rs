use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<u64> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().expect("Line should be a number"))
        .collect()
}

fn order(input: &[u64]) -> Vec<(u64, u64)> {
    let mut common = HashMap::new();
    for id in input {
        match common.get_mut(id) {
            Some(entry) => *entry += 1,
            None => {
                common.insert(id, 1_u64);
            }
        }
    }
    common
        .iter()
        .map(|s| (s.0.to_owned().to_owned(), s.1.to_owned()))
        .collect_vec()
}

#[aoc(day1, part1)]
fn part1(input: &[u64]) -> u64 {
    let mut res = order(input);
    res.sort_by_key(|a| std::cmp::Reverse(a.1));
    // println!("{res:?}");
    let mut iter = res.iter();
    iter.next().unwrap().0 * iter.next().unwrap().0 * iter.next().unwrap().0
}

#[aoc(day1, part2)]
fn part2(input: &[u64]) -> u64 {
    let mut res = order(input);
    res.sort_by_key(|a| a.1);
    // println!("{res:?}");
    let mut iter = res.iter();
    iter.next().unwrap().0 * iter.next().unwrap().0 * iter.next().unwrap().0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &'static str = "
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
        assert_eq!(part1(&parse(EXAMPLE_1)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_1)), 193050);
    }
}

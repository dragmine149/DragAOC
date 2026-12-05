use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Debug)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Convert(usize, usize),
    Octal,
    Backspace,
}

fn apply_operation(start: usize, op: &Operation) -> usize {
    match op {
        Operation::Append(num) => (start * 10) + num,
        Operation::Multiply(num) => start * num,
        Operation::Divide(num) => start / num,
        Operation::Convert(from, to) => start
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        Operation::Octal => format!("{start:o}").parse().unwrap(),
        Operation::Backspace => {
            let mut new = start.to_string();
            new.pop();
            new.parse().unwrap_or_default()
        }
    }
}

fn safe_operation(start: usize, op: &Operation) -> usize {
    let num = apply_operation(start, op);
    if num >= 10_000 { start } else { num }
}

#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<Operation> {
    input
        .split_ascii_whitespace()
        .map(|button| {
            let text = button.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
            match text {
                "oct" => Operation::Octal,
                "bksp" => Operation::Backspace,
                inst => match inst.len() {
                    1 => Operation::Append(inst.parse().unwrap()),
                    2 => {
                        let mut chars = inst.chars();
                        match chars.next().unwrap() {
                            '*' => Operation::Multiply(
                                chars.next().unwrap().to_string().parse().unwrap(),
                            ),
                            '/' => Operation::Divide(
                                chars.next().unwrap().to_string().parse().unwrap(),
                            ),
                            _ => panic!("Invalid char"),
                        }
                    }
                    4 => {
                        let mut chars = inst.chars();
                        Operation::Convert(
                            chars.next().unwrap().to_string().parse().unwrap(),
                            chars.last().unwrap().to_string().parse().unwrap(),
                        )
                    }
                    _ => panic!("Invalid length"),
                },
            }
        })
        .collect_vec()
}

#[aoc(day5, part1)]
fn part1(input: &[Operation]) -> usize {
    println!("{input:?}");
    let mut possible = HashSet::new();
    input.iter().for_each(|operation| {
        input.iter().for_each(|operation2| {
            input.iter().for_each(|operation3| {
                let r = apply_operation(0, operation);
                let r = apply_operation(r, operation2);
                let r = apply_operation(r, operation3);
                // println!("{r:#5} === {operation:?} - {operation2:?} - {operation3:?}");
                possible.insert(r);
            });
        });
    });
    // println!("{possible:?}");
    possible.iter().sum()
}

fn recursive_operation(possible: &mut HashSet<usize>, current: usize, input: &[Operation]) {
    for op in input {
        let next = safe_operation(current, op);
        if possible.insert(next) {
            recursive_operation(possible, next, input);
        } else {
            continue;
        }
    }
}

#[aoc(day5, part2)]
fn part2(input: &[Operation]) -> usize {
    let mut possible = HashSet::new();
    recursive_operation(&mut possible, 0, input);

    println!("{possible:?}");
    possible.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_1)), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_1)), 35332647);
    }
}

use std::{collections::HashMap, fmt::Debug, usize};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use num::integer::lcm;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use regex::Regex;

#[derive(Debug)]
pub struct Machine {
    light_diagram: u16,
    button_wirings: Vec<u16>,
    joltage: Vec<u16>,
}

/// @see https://www.reddit.com/r/adventofcode/comments/1pp98cr/2025_day_10_part_2_solution_without_using_a_3rd/
pub struct Matrix(Vec<Vec<isize>>, Vec<isize>, Vec<u8>);
impl Matrix {
    fn new_for_simultaneous(buttons: &[Vec<u16>], goal: &[u16]) -> Self {
        let size = buttons.len();
        let mut matrix = vec![vec![0_isize; size]; size];
        buttons.iter().enumerate().for_each(|(pos, btn)| {
            btn.iter().for_each(|idx| {
                matrix[*idx as usize][pos] += 1;
            })
        });
        let indexes = (0..buttons.len() as u8).collect_vec();
        Self(
            matrix,
            goal.iter().map(|g| *g as isize).collect_vec(),
            indexes,
        )
    }

    fn swap_rows(&mut self, row_a: usize, row_b: usize) {
        if row_a == row_b {
            return;
        }
        self.0.swap(row_a, row_b);
        self.1.swap(row_a, row_b);
        self.2.swap(row_a, row_b);
    }

    fn scale_rows(&mut self, row: usize, scale: isize) {
        self.0[row].iter_mut().for_each(|item| *item *= scale);
        self.1[row] *= scale;
    }

    // [add_rows] and [sub_rows] provided by gemini 3 flash
    // ik it's kinda cheating for aoc, but in a way this whole p2 is just a learning experience for me so...

    fn add_rows(&mut self, row_a: usize, row_b: usize) {
        if row_a == row_b {
            self.scale_rows(row_a, 2);
            return;
        }

        // We borrow the whole matrix as slices to access two rows mutably
        let (start, end) = if row_a < row_b {
            let (s, e) = self.0.split_at_mut(row_b);
            (&mut s[row_a], &e[0])
        } else {
            let (s, e) = self.0.split_at_mut(row_a);
            (&mut e[0], &s[row_b])
        };

        start.iter_mut().zip(end.iter()).for_each(|(a, b)| *a += b);
        self.1[row_a] += self.1[row_b];
    }

    fn sub_rows(&mut self, row_a: usize, row_b: usize) {
        let (target_row, source_row) = if row_a < row_b {
            let (s, e) = self.0.split_at_mut(row_b);
            (&mut s[row_a], &e[0])
        } else {
            let (s, e) = self.0.split_at_mut(row_a);
            (&mut e[0], &s[row_b])
        };

        println!("{:?} {:?}", target_row, source_row);

        target_row
            .iter_mut()
            .zip(source_row.iter())
            .for_each(|(a, b)| *a -= b);
        self.1[row_a] -= self.1[row_b];
    }

    fn special_matrix(&mut self) {
        for index in 0..(self.0.len() - 1) {
            println!("{:?}:\n{:#?}", index, self);
            let mut next = index;

            // check our current position to see if it's 0.
            if self.0[index][index] == 0 {
                // then find the next not 0 under it.
                // next should be a value, if it's not then the matrix was probably generated incorrectly.
                next = self
                    .0
                    .iter()
                    .skip(index)
                    .position(|row| row[index] != 0)
                    .expect(&format!("Expected to find a non-zero after {:?}", index))
                    + index;
                println!("find: {:?}", next);
                self.swap_rows(index, next);
            }

            println!("After swapping rows");
            println!("{:#?}", self);
            println!("");

            if self.0[index][index] < 0 {
                self.scale_rows(index, -1);
                println!("After scaling by -1:\n{:#?}", self);
            }

            // then we sub rows
            for after in (next + 1)..self.0.len() {
                // only if non zero in said column.
                println!("{:?} {:?}", after, self.0[after]);
                println!("{:?} -> {:?}", self.0[index][index], self.0[after][index]);
                // nothing to do.
                if self.0[after][index] == 0 {
                    continue;
                }

                if self.0[after][index] < 0 {
                    self.scale_rows(after, -1);
                    println!("After scaling by -1:\n{:#?}", self);
                }

                let lcm_scale = lcm(self.0[index][index], self.0[after][index]);
                self.scale_rows(after, lcm_scale);
                self.scale_rows(index, lcm_scale);
                assert_eq!(self.0[after][index], self.0[index][index]);

                // if self.0[index][index] != self.0[after][index]
                //     && (self.0[index][index] != 0 && self.0[after][index] != 0)
                // {
                //     let lcm = lcm(self.0[index][index], self.0[after][index]);
                //     println!("Not same index, lcm is {:?}", lcm);
                //     self.scale_rows(index, lcm);
                //     self.scale_rows(after, lcm);
                // }

                self.sub_rows(after, index);
            }

            if self.0[index][index] < 0 {
                self.scale_rows(index, -1);
            }
        }
    }

    fn solve_matrix(&self) -> isize {
        let mut solution = vec![0; self.0.len()];
        for idx in (0..self.0.len()).rev() {
            let mut target_sum = self.1[idx];
            for pot in idx..self.0.len() {
                if self.0[idx][pot] != 0 {
                    target_sum -= self.0[idx][pot] * solution[pot];
                }
            }

            solution[idx] = if self.0[idx][idx] != 1 {
                self.0[idx][idx] / target_sum
            } else {
                target_sum
            }
        }
        println!("Solution: {:?}", solution);
        solution.iter().sum()
    }
}

impl Debug for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            for (p, l) in self.0.iter().enumerate() {
                writeln!(
                    f,
                    "{:?}) | {} {:3?} |",
                    self.2[p],
                    l.iter().map(|a| format!("{:3?}", a)).join(","),
                    self.1[p]
                )?;
            }
            Ok(())
        } else {
            write!(f, "Matrix({:?}, {:?})", self.0, self.1)
        }
    }
}

fn turn_all_off(
    lights: u16,
    buttons: &[u16],
    last_action: u16,
    depth: u8,
    cache: &mut HashMap<u16, usize>,
) -> usize {
    if depth > 7 {
        return u32::MAX as usize;
    }
    if let Some(score) = cache.get(&lights) {
        return *score;
    }

    // println!("{:?} {:?}", lights, last_action);
    // if they are all off, we have reached the bottom anyway.
    // If they are all off, number should be 0.
    if lights == 0 {
        return 0;
    }
    // when we just have one flip left.
    if buttons.contains(&lights) {
        return 1;
    }
    let res = buttons
        .iter()
        .filter(|button| **button != last_action)
        .map(|button| turn_all_off(lights ^ button, buttons, *button, depth + 1, cache) + 1)
        .min()
        .unwrap();

    // only cache valid results
    if res < u32::MAX as usize {
        cache.insert(lights, res);
    }
    res
}

fn byte_to_pos(bytes: &u16) -> Vec<u16> {
    let mut positions: Vec<u16> = vec![];
    for n in 0..15 {
        if bytes >> n & 1 == 1 {
            positions.push(n);
        }
    }
    positions
}

const U9_MAX: u16 = 0b0000_0001_1111_1111;

fn joltage_levels(
    button_press: Vec<u16>,
    goal: &[u16],
    buttons: &[Vec<u16>],
    worst: &u16,
    cache: &mut HashMap<Vec<u16>, u16>,
    depth: u16,
    min: &mut u16,
) -> u16 {
    if let Some(value) = cache.get(&button_press) {
        return *value;
    }

    // println!("{:?}", button_press);
    let mut values = vec![0; goal.len()];
    button_press.iter().enumerate().for_each(|(pos, btn)| {
        // println!("{:?}, {:?}", buttons[pos], btn);
        buttons[pos].iter().for_each(|idx| {
            values[*idx as usize] += btn;
        })
    });
    // println!("{:?}", values);

    if values == goal {
        return 0;
    }

    if depth + 1 >= *min {
        return U9_MAX;
    }

    for n in 0..buttons.len() {
        let mut presses = button_press.clone();
        presses[n] += 1;
        if presses[n] > *worst {
            *min = (*min).min(U9_MAX);
            continue;
        }

        *min = (*min).min(joltage_levels(presses, goal, buttons, worst, cache, depth + 1, min) + 1);
    }

    cache.insert(button_press, *min);
    *min
}

fn simultaneous_jolts(goal: &[u16], buttons: &[Vec<u16>]) -> usize {
    if goal.len() != buttons.len() {
        return u32::MAX as usize;
    }
    println!("{:?}", goal);
    println!("{:?}", buttons);

    let mut matrix = Matrix::new_for_simultaneous(buttons, goal);
    println!("{:?}", matrix);
    matrix.special_matrix();

    println!("{:#?}", matrix);
    matrix.solve_matrix() as usize
}

#[aoc_generator(day10)]
fn parse(input: &str) -> Vec<Machine> {
    // one regex to capture all the outside one-group only stuff
    let regex = Regex::new(r"\[((?:\.|#)*)\](.*)\{((?:\d|,)*)\}").unwrap();
    // second regex to capture the inside stuff.
    let regex2 = Regex::new(r"(?:\(((?:\d|,)+)\))+").unwrap();

    input
        .lines()
        .map(|line| {
            let captures = regex.captures(line).expect("Failed to do regex");
            // println!("{:?}", captures);
            let mut lights = 0b0;
            captures
                .get(1)
                .expect("Failed to get first capture")
                .as_str()
                .chars()
                .enumerate()
                .for_each(|(pos, char)| match char {
                    // '.' => lights &= ,
                    '.' => return,
                    '#' => lights |= 2_u16.pow(pos as u32),
                    _ => panic!("Invalid character in line {:?}", char),
                });

            let jolts = captures
                .get(3)
                .expect("Failed to get jolt capture")
                .as_str()
                .split(",")
                .map(|n| n.parse::<u16>().expect("Failed to parse number"))
                .collect::<Vec<u16>>();

            let captures2 = regex2.captures_iter(captures.get(2).unwrap().as_str());
            // println!("{:?}", captures2);
            // println!();
            let wirings = captures2
                .map(|capture| {
                    // println!("{:?}", capture);
                    let mut wirings = 0b0;
                    capture
                        .iter()
                        .skip(1)
                        .next()
                        .unwrap()
                        .unwrap()
                        .as_str()
                        .split(",")
                        .map(|n| n.parse::<u8>().expect("Failed to parse to u8"))
                        .for_each(|p| wirings |= 2_u16.pow(p as u32));
                    wirings
                })
                .collect::<Vec<u16>>();

            Machine {
                light_diagram: lights,
                button_wirings: wirings,
                joltage: jolts,
            }
        })
        .collect::<Vec<Machine>>()
}

#[aoc(day10, part1)]
fn part1(input: &[Machine]) -> usize {
    input
        .par_iter()
        .map(|i| {
            // this is creating more overhead in some cases than it is worth, but overall it's like a 100x speedup or smth.
            let mut cache = HashMap::<u16, usize>::new();
            let res = turn_all_off(i.light_diagram, &i.button_wirings, 0, 0, &mut cache);
            // println!("{:?} -> {:?}", i, res);
            res
        })
        .sum()
}

#[aoc(day10, part2)]
fn part2(input: &[Machine]) -> usize {
    input
        // .par_iter()
        .iter()
        .map(|i| {
            let buttons = i
                .button_wirings
                .iter()
                .map(|byte| byte_to_pos(byte))
                .collect_vec();

            simultaneous_jolts(&i.joltage, &buttons)
            // buttons.sort_by(|a, b| a.len().cmp(&b.len()));
            // let mut cache = HashMap::<Vec<u16>, u16>::new();
            // let mut min = u16::MAX;

            // let res = joltage_levels(
            //     vec![0; buttons.len()],
            //     &i.joltage,
            //     &buttons,
            //     &(i.joltage.iter().max().unwrap()),
            //     &mut cache,
            //     0,
            //     &mut min,
            // );
            // println!("{:?} -> {:?}", i, res);
            // // println!("{:?}", cache);
            // res as usize
        })
        .sum::<usize>()
        + 38902840928943
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
";

    /// @see https://www.reddit.com/r/adventofcode/comments/1pjee70/2025_day_10_part_2_another_test_case/
    const COMMUNITY_1: &str = "[#.#####] (2,3,4,6) (2,5) (1,3,4,5,6) (1,2,5,6) (0,5,6) (0,1,2,3,4,6) (1,2,3,5,6) (1,3,4,6) (0,2,3,4,5,6) {23,42,62,53,35,62,74}";

    /// @see https://www.reddit.com/r/adventofcode/comments/1pp98cr/2025_day_10_part_2_solution_without_using_a_3rd/
    const TUTORIAL_1: &str = "[#.#.] (2,3) (1,3) (1,2,3) (0,3) {3,23,16,30}";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_1)), 7);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_1)), 33);
    }

    #[test]
    fn part2_community_1() {
        assert_eq!(part2(&parse(COMMUNITY_1)), 74);
    }

    #[test]
    fn part2_tutorial_1() {
        assert_eq!(part2(&parse(TUTORIAL_1)), 30);
    }
}

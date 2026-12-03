use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Cell {
    Ground,
    Tree,
}

#[aoc_generator(day3)]
fn parse(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|char| match char {
                    '.' => Cell::Ground,
                    '#' => Cell::Tree,
                    _ => panic!("Character should not exist"),
                })
                .collect_vec()
        })
        .collect_vec()
}

#[aoc(day3, part1)]
fn part1(input: &[Vec<Cell>]) -> usize {
    // println!("{:?}x{:?}", input.len(), input.first().unwrap().len());
    let len = input.len();

    let mut total = 0;
    for (yidx, yv) in input.iter().enumerate() {
        for (xidx, xv) in yv.iter().enumerate() {
            if *xv != Cell::Tree {
                continue;
            }
            let limit = (len - xidx).min(len - yidx);
            for dist in 1..limit {
                let brow = input.get(yidx + dist).expect("This should be within range");
                let bl = brow.get(xidx).expect("This should be within range");
                if *bl != Cell::Tree {
                    continue;
                }

                let tr = yv.get(xidx + dist).expect("This should be within range");
                if *tr != Cell::Tree {
                    continue;
                }

                let br = brow.get(xidx + dist).expect("This should be within range");
                if *br != Cell::Tree {
                    continue;
                }

                // println!(
                //     "[{:?}, {:?}, {:?}, {:?}]",
                //     (xidx, yidx),
                //     (xidx + dist, yidx),
                //     (xidx, yidx + dist),
                //     (xidx + dist, yidx + dist)
                // );
                total += 1;
            }
        }
    }

    total
}

// SAFETY: dist will never be outside of len.
unsafe fn check_cell(input: &[Vec<Cell>], x: &usize, y: &usize) -> bool {
    unsafe { *input.get(*y).unwrap_unchecked().get(*x).unwrap_unchecked() == Cell::Ground }
}

fn dist(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt()
}

fn contains(history: &[[(usize, usize); 4]], check: [(usize, usize); 4]) -> bool {
    history
        .iter()
        .any(|entry| entry.iter().all(|v| check.contains(v)))
}

#[aoc(day3, part2)]
fn part2(input: &[Vec<Cell>]) -> usize {
    // println!("{:?}x{:?}", input.len(), input.first().unwrap().len());
    let len = input.len();

    let mut history = Vec::new();

    let mut total = 0;
    for ydist in 0..len {
        for xdist in 0..len {
            if unsafe { check_cell(input, &xdist, &ydist) } {
                continue;
            }

            // a rotated square will never be on the same line.
            for ydist2 in ydist..len {
                // however coords can be before xdist
                for xdist2 in 0..len {
                    if unsafe { check_cell(input, &xdist2, &ydist2) } {
                        continue;
                    }

                    let line = dist(xdist as f64, ydist as f64, xdist2 as f64, ydist2 as f64);

                    //
                    let mut first_line = (0, 0);
                    let mut second_line = (0, 0);
                    println!("---");
                    // now that we have our line... Redo the search
                    for ydist3 in ydist..len {
                        for xdist3 in 0..len {
                            if ydist3 == ydist2 && xdist3 == xdist2
                                || unsafe { check_cell(input, &xdist3, &ydist3) }
                            {
                                continue;
                            }

                            // however this time. Check the line lengths.
                            let p3line: f64 =
                                dist(xdist as f64, ydist as f64, xdist3 as f64, ydist3 as f64);
                            if p3line == line {
                                println!("{xdist3}, {ydist3}");
                                first_line = (xdist3, ydist3);
                            }

                            // this does p2 to p4 but in loop p3.
                            let p4line =
                                dist(xdist2 as f64, ydist2 as f64, xdist3 as f64, ydist3 as f64);
                            if p4line == line {
                                println!("{xdist3}, {ydist3}");
                                second_line = (xdist3, ydist3);
                            }
                        }
                    }

                    let check = [(xdist, ydist), (xdist2, ydist2), first_line, second_line];
                    if first_line.0 != 0
                        && first_line.1 != 0
                        && second_line.0 != 0
                        && second_line.1 != 0
                        && !contains(&history, check)
                    {
                        history.push(check);
                        println!("match");
                        total += 1;
                    }
                }
            }
        }
    }

    println!("{history:?}");
    total + part1(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &'static str = "#...#
.....
.....
.....
#...#
";

    const EXAMPLE_2: &'static str = ".#..#
.....
.....
.#..#
.....
";

    const EXAMPLE_3: &'static str = ".....
.....
.##..
.##..
.....
";

    const EXAMPLE_4: &'static str = "#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_5: &'static str = "#..#
.##.
.##.
#..#
";

    const EXAMPLE_6: &'static str = "#...#
.....
..#.#
.....
#.#.#
";

    const EXAMPLE_7: &'static str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const EXAMPLE_8: &'static str = ".##..
.##.#
.....
#.##.
..##.
";

    const EXAMPLE_9: &'static str = "#.#.#
.....
#.#.#
.....
#.#.#
";

    const EXAMPLE_10: &'static str = "#####
#####
#####
#####
#####
";

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse(EXAMPLE_1)), 1);
    }
    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse(EXAMPLE_2)), 1);
    }
    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse(EXAMPLE_3)), 1);
    }
    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse(EXAMPLE_4)), 1);
    }
    #[test]
    fn part1_example5() {
        assert_eq!(part1(&parse(EXAMPLE_5)), 2);
    }
    #[test]
    fn part1_example6() {
        assert_eq!(part1(&parse(EXAMPLE_6)), 2);
    }
    #[test]
    fn part1_example7() {
        assert_eq!(part1(&parse(EXAMPLE_7)), 2);
    }
    #[test]
    fn part1_example8() {
        assert_eq!(part1(&parse(EXAMPLE_8)), 2);
    }
    #[test]
    fn part1_example9() {
        assert_eq!(part1(&parse(EXAMPLE_9)), 5);
    }
    #[test]
    fn part1_example10() {
        assert_eq!(part1(&parse(EXAMPLE_10)), 30);
    }

    const EXAMPLE_11: &'static str = ".#...
....#
.....
#....
...#.
";

    const EXAMPLE_12: &'static str = "..#..
.....
#...#
.....
..#..
";

    const EXAMPLE_13: &'static str = "....#..
.......
#......
.......
......#
.......
..#....
";

    const EXAMPLE_14: &'static str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    const EXAMPLE_15: &'static str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const EXAMPLE_16: &'static str = "#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_17: &'static str = "#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn part2_example1() {
        assert_eq!(part2(&parse(EXAMPLE_1)), 1);
    }
    #[test]
    fn part2_example2() {
        assert_eq!(part2(&parse(EXAMPLE_11)), 1);
    }
    #[test]
    fn part2_example3() {
        assert_eq!(part2(&parse(EXAMPLE_12)), 1);
    }
    #[test]
    fn part2_example4() {
        assert_eq!(part2(&parse(EXAMPLE_13)), 1);
    }
    #[test]
    fn part2_example5() {
        assert_eq!(part2(&parse(EXAMPLE_14)), 6);
    }
    #[test]
    fn part2_example6() {
        assert_eq!(part2(&parse(EXAMPLE_15)), 6);
    }
    #[test]
    fn part2_example7() {
        assert_eq!(part2(&parse(EXAMPLE_16)), 5);
    }
    #[test]
    fn part2_example8() {
        assert_eq!(part2(&parse(EXAMPLE_17)), 196);
    }
}

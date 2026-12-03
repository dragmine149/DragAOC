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
fn check_cell(input: &[Vec<Cell>], x: &isize, y: &isize) -> bool {
    if *x < 0 || *y < 0 {
        return true;
    }
    match input.get(*y as usize) {
        Some(v) => match v.get(*x as usize) {
            Some(v) => *v == Cell::Ground,
            _ => true,
        },
        _ => true,
    }
}

#[aoc(day3, part2)]
fn part2(input: &[Vec<Cell>]) -> usize {
    // println!("{:?}x{:?}", input.len(), input.first().unwrap().len());
    let len = input.len();

    let mut total = 0;
    for ydist in 0..len {
        for xdist in 0..len {
            let a = (xdist as isize, ydist as isize);
            if check_cell(input, &a.0, &a.1) {
                continue;
            }

            for ydist2 in (ydist + 1)..len {
                for xdist2 in 1..len {
                    let b = (xdist2 as isize, ydist2 as isize);
                    if check_cell(input, &b.0, &b.1) {
                        continue;
                    }

                    let delta_x = xdist2 as isize - xdist as isize;
                    let delta_y = ydist2 as isize - ydist as isize;
                    if delta_x < 0 || delta_y < 0 {
                        continue;
                    }

                    let c = (
                        (xdist as isize - delta_y as isize),
                        (ydist as isize + delta_x as isize),
                    );
                    // println!("c2");
                    if check_cell(input, &c.0, &c.1) {
                        continue;
                    }
                    let d = (
                        (xdist as isize + delta_x as isize - delta_y as isize),
                        (ydist as isize + delta_x as isize + delta_y as isize),
                    );
                    // println!("c3");
                    if check_cell(input, &d.0, &d.1) {
                        continue;
                    }
                    if a == b || a == c || a == d || b == c || b == d || c == d {
                        continue;
                    }

                    println!(
                        "{:?} {:?} {:?} {:?} (dx: {}, dy: {})",
                        a, b, c, d, delta_x, delta_y
                    );
                    total += 1;
                }
            }
        }
    }

    total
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

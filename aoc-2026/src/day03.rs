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

#[aoc(day3, part2)]
fn part2(input: &[Vec<Cell>]) -> usize {
    // println!("{:?}x{:?}", input.len(), input.first().unwrap().len());
    let len = input.len();

    let mut total = 0;
    for ydist in 0..len {
        for xdist in 0..len {
            if unsafe { check_cell(input, &xdist, &ydist) } {
                continue;
            }

            for ydist2 in ydist..len {
                for xdist2 in 0..len {
                    if unsafe { check_cell(input, &xdist2, &ydist2) } {
                        continue;
                    }

                    if ydist == ydist2 && xdist == xdist2 {
                        continue;
                    }

                    println!("----");
                    println!("[{} {}] to [{} {}]", xdist, ydist, xdist2, ydist2);
                    let line_dist = dist(xdist as f64, ydist as f64, xdist2 as f64, ydist2 as f64);
                    for ydist3 in ydist2..len {
                        for xdist3 in 0..len {
                            if unsafe { check_cell(input, &xdist3, &ydist3) } {
                                continue;
                            }
                            if ydist3 == ydist && xdist3 == xdist {
                                continue;
                            }
                            let cell_dist =
                                dist(xdist as f64, ydist as f64, xdist3 as f64, ydist3 as f64);
                            if cell_dist != line_dist {
                                continue;
                            }
                            println!("[{}, {}]", xdist3, ydist3);
                            for ydist4 in ydist3..len {
                                for xdist4 in 0..len {
                                    if unsafe { check_cell(input, &xdist4, &ydist4) } {
                                        continue;
                                    }
                                    if ydist4 == ydist2 && xdist2 == xdist4 {
                                        continue;
                                    }
                                    let cell_dist2 = dist(
                                        xdist as f64,
                                        ydist as f64,
                                        xdist3 as f64,
                                        ydist3 as f64,
                                    );
                                    if cell_dist2 != line_dist {
                                        continue;
                                    }
                                    println!("found! [{}, {}]", xdist4, ydist4);
                                    total += 1;
                                }
                            }
                        }
                    }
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

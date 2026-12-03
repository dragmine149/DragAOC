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

// #[aoc(day3, part2)]
// fn part2(input: &str) -> String {
//     todo!()
// }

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

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}

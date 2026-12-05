use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Data {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

#[aoc_generator(day3)]
fn parse(input: &str) -> Vec<Data> {
    input
        .lines()
        .map(|line| {
            // println!("{line}");
            let mut splitn = line.splitn(4, " ");
            // println!("{:?}", splitn.clone().collect_vec());
            splitn.next();
            splitn.next();
            let pos = splitn.next().unwrap().split_once(",").unwrap();
            let size = splitn.next().unwrap().split_once("x").unwrap();
            Data {
                x: pos.0.parse().unwrap(),
                y: pos.1.replace(":", "").parse().unwrap(),
                w: size.0.parse().unwrap(),
                h: size.1.parse().unwrap(),
            }
        })
        .collect_vec()
}

use std::fmt::Display;
fn debug_grid<T: Display>(grid: &[Vec<T>]) {
    for y in grid {
        println!("{}", y.iter().join(""))
    }
}

#[aoc(day3, part1)]
fn part1(input: &[Data]) -> usize {
    let mut grid = vec![vec![0; 1000]; 1000];
    input.iter().enumerate().for_each(|(id, elf)| {
        let id = id + 1;
        // println!("{elf:?}");
        for h in 0..elf.h {
            for w in 0..elf.w {
                // println!("[{},{}]", h + elf.y, w + elf.x);
                let c = grid[h + elf.y][w + elf.x];
                // println!("{c}");
                if c != 0 {
                    grid[h + elf.y][w + elf.x] = -1;
                } else {
                    grid[h + elf.y][w + elf.x] = id as isize;
                }
            }
        }
    });
    // println!("{grid:?}");
    debug_grid(&grid);

    grid.iter()
        .map(|r| r.iter().filter(|x| **x == -1).count())
        .sum()
}

// Source: https://www.reddit.com/r/adventofcode/s/KScBhFojiX
fn overlap(corners: [(usize, usize); 2], elf_corners: [(usize, usize); 2]) -> bool {
    corners[1].0 > elf_corners[0].0
        && elf_corners[1].0 > corners[0].0
        && corners[1].1 > elf_corners[0].1
        && elf_corners[1].1 > corners[0].1
}

fn valid_claim(corners: [(usize, usize); 2], input: &[Data]) -> bool {
    for elf in input {
        let elf_corners = [(elf.x, elf.y), (elf.x + elf.w - 1, elf.y + elf.h - 1)];
        if elf_corners == corners {
            continue;
        }
        println!(
            "{corners:?}, {elf_corners:?} - {}",
            overlap(corners, elf_corners)
        );
        if overlap(corners, elf_corners) {
            return false;
        }
    }
    true
}

#[aoc(day3, part2)]
fn part2(input: &[Data]) -> usize {
    println!("{}", overlap([(5, 5), (6, 6)], [(1, 3), (4, 6)]));
    println!("{}", overlap([(0, 10), (5, 5)], [(10, 0), (15, 0)]));

    for (id, claim) in input.iter().enumerate() {
        let corners = [
            (claim.x, claim.y),
            (claim.x + claim.w - 1, claim.y + claim.h - 1),
        ];

        if valid_claim(corners, input) {
            println!("Lone elf: {}", id + 1);
            return id + 1;
        }
    }
    panic!("no elf");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2
"
            )),
            4
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2
"
            )),
            3
        );
    }
}

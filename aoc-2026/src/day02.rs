use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<u8> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!("Invalid character"),
        })
        .collect_vec()
}

#[aoc(day2, part1)]
fn part1(input: &[u8]) -> usize {
    let mut total_move = 0;
    let mut pos = 1;
    for instruction in input {
        let diff = if instruction < &pos {
            (6 - pos) + instruction
        } else if instruction == &pos {
            6
        } else {
            instruction - pos
        };
        total_move += diff as usize;

        pos = *instruction;
        println!("{total_move} {pos}");
    }

    total_move
}

// #[aoc(day2, part2)]
// fn part2(input: &str) -> String {
//     todo!()
// }

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &'static str = "obbvb";
    const EXAMPLE_2: &'static str = "roygbv";
    const EXAMPLE_3: &'static str = "vbgyor";
    const EXAMPLE_4: &'static str = "vvvvvv";

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse(EXAMPLE_1)), 16);
    }
    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse(EXAMPLE_2)), 11);
    }
    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse(EXAMPLE_3)), 30);
    }
    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse(EXAMPLE_4)), 35);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}

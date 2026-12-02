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

fn calc_diff(instruction: &u8, pos: &u8) -> u8 {
    if instruction < pos {
        (6 - pos) + instruction
    } else if instruction == pos {
        6
    } else {
        instruction - pos
    }
}

#[aoc(day2, part1)]
fn part1(input: &[u8]) -> usize {
    let mut total_move = 0;
    let mut pos = 1;
    for instruction in input {
        let diff = calc_diff(instruction, &pos);
        total_move += diff as usize;

        pos = *instruction;
        // println!("{total_move} {pos}");
    }

    total_move
}

#[aoc(day2, part2)]
fn part2(input: &[u8]) -> usize {
    let mut work = input.to_vec();
    // let mut path = vec![];
    let mut total = 0;
    let mut pos = 1_u8;
    while !work.is_empty() {
        match work.iter().position(|x| x == &pos) {
            Some(next) => {
                total += 6;
                work.remove(next);
                // path.push(pos);
            }
            None => {
                for i in (1..=6).rev() {
                    if let Some(next) = work.iter().position(|x| x == &i) {
                        work.remove(next);
                        total += calc_diff(&i, &pos) as usize;
                        pos = i;
                        // path.push(i);
                        break;
                    }
                }

                // let mut next_pos = 6;
                // while !work.contains(&next_pos) {
                //     next_pos -= 1;
                //     if next_pos < pos {
                //         println!("next pos err");
                //         return total;
                //     };
                // }
                // total += (next_pos - pos) as usize;
                // work.remove(work.iter().position(|x| x == &next_pos).unwrap());
                // path.push(next_pos);
                // pos = next_pos;
            }
        }
    }

    // println!("{path:?}");
    total
}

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

    const EXAMPLE_5: &'static str = "rybryb";
    const EXAMPLE_6: &'static str = "vrvbvg";
    const EXAMPLE_7: &'static str = "groovyyoyo";
    const EXAMPLE_8: &'static str = "roygbvroygbvroygbv";

    #[test]
    fn part2_example1() {
        assert_eq!(part2(&parse(EXAMPLE_5)), 32);
    }
    #[test]
    fn part2_example2() {
        assert_eq!(part2(&parse(EXAMPLE_6)), 33);
    }
    #[test]
    fn part2_example3() {
        assert_eq!(part2(&parse(EXAMPLE_7)), 55);
    }
    #[test]
    fn part2_example4() {
        assert_eq!(part2(&parse(EXAMPLE_8)), 103);
    }
}

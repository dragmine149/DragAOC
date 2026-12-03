use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| line.trim().parse().expect("Can't parse line"))
        .collect_vec()
}

#[aoc(day1, part1)]
fn part1(input: &[i32]) -> i32 {
    input.iter().sum()
}

#[aoc(day1, part2)]
fn part2(input: &[i32]) -> i32 {
    let mut seen = vec![];
    let mut sum = 0;
    // let mut iters = 0;
    loop {
        // iters += 1;
        for freq in input {
            sum += freq;
            if seen.contains(&sum) {
                // println!("{:?}", seen.len());
                // println!("{iters:?}");
                return sum;
            }
            seen.push(sum);
        }
    }
}

#[aoc(day1, part2, small)]
fn part2_small(input: &[i32]) -> i32 {
    let mut seen = vec![];
    let mut sum = 0;
    for freq in input {
        sum += freq;
        seen.push(sum);
    }
    // println!("{sum:?}");
    println!("{seen:?}");
    println!("{:?}", seen.len());

    let mut new = seen.clone();
    let mut iter = 0;
    loop {
        for (idx, freq) in new.iter_mut().enumerate() {
            *freq += sum;
            // if *freq == 61126 {
            //     panic!("e")
            // }
            if seen.contains(&*freq) {
                println!("{idx:?}");
                println!("{new:?}");
                println!("{iter}");
                return new[idx];
            }
        }
        iter += 1;
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn part1_example() {
//         assert_eq!(part1(&parse("<EXAMPLE>")), "<RESULT>");
//     }

//     #[test]
//     fn part2_example() {
//         assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
//     }
// }

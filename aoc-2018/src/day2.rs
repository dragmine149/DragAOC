use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

#[aoc(day2, part1)]
fn part1(input: &[Vec<char>]) -> usize {
    let checksum = input.iter().fold((0, 0), |acc, line| {
        let counts = line.iter().counts();
        (
            acc.0 + counts.values().contains(&3) as usize,
            acc.1 + counts.values().contains(&2) as usize,
        )
    });
    checksum.0 * checksum.1
}

#[aoc(day2, part2)]
fn part2(input: &[Vec<char>]) -> String {
    let mut res = String::new();
    input.iter().for_each(|line| {
        input.iter().for_each(|line2| {
            if line == line2 {
                return;
            }

            let mut count = 0;
            for (idx, c) in line.iter().enumerate() {
                if c != line2.get(idx).unwrap() {
                    if count != 0 {
                        return;
                    }
                    count = idx;
                }
            }
            println!("{line:?} - {line2:?}");
            let mut lclone = line.clone();
            lclone.remove(count);
            res = lclone.iter().collect();

            if !res.is_empty() {
                return;
            }
        });
        if !res.is_empty() {
            return;
        }
    });

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "abcdef
bababc
abbcde
abcccd
aabcdd
abcdee
ababab"
            )),
            12
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "abcde
fghij
klmno
pqrst
fguij
axcye
wvxyz
"
            )),
            "fgij"
        );
    }
}

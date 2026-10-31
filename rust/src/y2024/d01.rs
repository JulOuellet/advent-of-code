use std::collections::HashMap;

use crate::solution::Solution;

pub struct Day;

impl Solution for Day {
    type Part1 = u64;
    type Part2 = u64;

    fn part1(input: &str) -> u64 {
        let (mut left, mut right) = parse_input(input);

        left.sort_unstable();
        right.sort_unstable();

        left.iter()
            .enumerate()
            .map(|(i, l)| l.abs_diff(right[i]))
            .sum()
    }

    fn part2(input: &str) -> u64 {
        let (left, right) = parse_input(input);

        let mut right_counts: HashMap<u64, u64> = HashMap::new();
        for r in &right {
            *right_counts.entry(*r).or_insert(0) += 1;
        }

        left.iter()
            .map(|l| l * right_counts.get(l).copied().unwrap_or(0))
            .sum()
    }
}

fn parse_input(input: &str) -> (Vec<u64>, Vec<u64>) {
    let mut left = Vec::new();
    let mut right = Vec::new();

    for line in input.lines() {
        let mut parts = line.split_whitespace();
        left.push(parts.next().unwrap().parse::<u64>().unwrap());
        right.push(parts.next().unwrap().parse::<u64>().unwrap());
    }

    (left, right)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE: &str = indoc! {"
        3   4
        4   3
        2   5
        1   3
        3   9
        3   3
    "};

    #[test]
    fn test_part1() {
        assert_eq!(Day::part1(EXAMPLE), 11);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day::part2(EXAMPLE), 31);
    }
}

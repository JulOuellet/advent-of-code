use crate::solution::Solution;

pub struct Day;

impl Solution for Day {
    type Part1 = u64;
    type Part2 = u64;

    fn part1(input: &str) -> u64 {
        let reports: Vec<Vec<i64>> = parse_input(input);
        let mut valid_reports: u64 = 0;

        for report in reports {
            if is_safe(report) {
                valid_reports += 1;
            }
        }

        valid_reports
    }

    fn part2(input: &str) -> u64 {
        let reports: Vec<Vec<i64>> = parse_input(input);

        0
    }
}

fn parse_input(input: &str) -> Vec<Vec<i64>> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect()
}

fn is_safe(report: Vec<i64>) -> bool {
    let increasing = report.windows(2).all(|w| (1..=3).contains(&(w[1] - w[0])));
    let decreasing = report.windows(2).all(|w| (1..=3).contains(&(w[0] - w[1])));

    increasing || decreasing
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE: &str = indoc! {"
        7 6 4 2 1
        1 2 7 8 9
        9 7 6 2 1
        1 3 2 4 5
        8 6 4 4 1
        1 3 6 7 9
    "};

    #[test]
    fn test_part1() {
        assert_eq!(Day::part1(EXAMPLE), 2);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day::part2(EXAMPLE), 4);
    }
}

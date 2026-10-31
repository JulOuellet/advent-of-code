use std::fmt::Display;

pub trait Solution {
    type Part1: Display;
    type Part2: Display;

    fn part1(input: &str) -> Self::Part1;
    fn part2(input: &str) -> Self::Part2;
}

mod solution;
mod y2024;

use solution::Solution;

fn solve<S: Solution>(input: &str, part: Option<u32>) {
    match part {
        Some(1) => println!("{}", S::part1(input)),
        Some(2) => println!("{}", S::part2(input)),
        None => {
            println!("{}", S::part1(input));
            println!("{}", S::part2(input));
        }
        Some(p) => panic!("Part must be 1 or 2, got {p}"),
    }
}

fn main() {
    let args: Vec<u32> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();

    let (year, day, part) = match args[..] {
        [year, day] => (year, day, None),
        [year, day, part] => (year, day, Some(part)),
        _ => panic!("usage: aoc <year> <day> [part]"),
    };

    let input = std::io::read_to_string(std::io::stdin()).unwrap();

    match year {
        2024 => y2024::run(day, &input, part),
        _ => panic!("no solutions for {year}"),
    }
}

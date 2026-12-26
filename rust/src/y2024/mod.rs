pub mod d01;
pub mod d02;

pub fn run(day: u32, input: &str, part: Option<u32>) {
    match day {
        1 => crate::solve::<d01::Day>(input, part),
        2 => crate::solve::<d02::Day>(input, part),
        _ => panic!("no solution for 2024 day {day}"),
    }
}

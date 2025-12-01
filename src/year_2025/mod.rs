#[allow(unused)]
use crate::read_puzzle_input;
use crate::year_2025::day1::day_1_second;

pub mod day1;

pub fn solve() {
	let input = read_puzzle_input("src/year_2025/day1.txt");
	// day_1_first(input);
	day_1_second(input);
}
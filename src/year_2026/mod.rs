#[allow(unused)]
use crate::read_puzzle_input;
use crate::year_2026::{day1::{day_1_first, day_1_second}, day2::{day_2_first, day_2_second}};

pub mod day1;
pub mod day2;
pub fn solve() {
	let input = read_puzzle_input("src/year_2026/day2.txt").trim().to_string();
	// day_1_first(input);
	// day_1_second(input);
	// day_2_first(input);
	day_2_second(input);
	// day_3_first(input);
	// day_3_second(input);
	// day_4_first(input);
	// day_4_second(input);
	// day_5_first(input);
	// day_5_second(input);
	// day_6_first(input);
	// day_6_second(input);
	// day_7_first(input);
	// day_7_second(input);
	// day_8_first(input);
	// day_9_first(input);
	// day_9_second(input);
	// day_10_first(input);
	// day_10_second(input);
}
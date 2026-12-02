#[allow(unused)]
use crate::read_puzzle_input;
use crate::year_2025::{day1::day_1_second, day2::{day_2_first, day_2_second}, day3::{day_3_first, day_3_second}, day4::{day_4_first, day_4_second}, day5::{day_5_first, day_5_second}, day6::{day_6_first, day_6_second}, day7::{day_7_first, day_7_second}, day8::day_8_first, day9::{day_9_first, day_9_second}, day10::{day_10_first, day_10_second}, day11::{day_11_first, day_11_second}};

pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;
pub mod day9;
pub mod day10;
pub mod day11;

pub fn solve() {
	// let input = read_puzzle_input("src/year_2025/day8.txt").trim().to_string();
	let input = read_puzzle_input("src/year_2025/day11.txt").trim().to_string();
	// day_1_first(input);
	// day_1_second(input);
	// day_2_first(input);
	// day_2_second(input);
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
	day_11_second(input);
}
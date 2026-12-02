use std::cmp::Reverse;
use std::collections::HashMap;
use std::collections::BinaryHeap;

pub fn day_1_first(input: String) {
	let mut map = HashMap::new();
	for line in input.lines() {
		let val = line.parse::<i64>().unwrap();
		*map.entry(val).or_insert(0_i64) += 1;
	}

	let mut h = map.into_iter().map(|(k, v)| (v, k)).collect::<BinaryHeap<_>>();
	let (a, b, c) = (h.pop().unwrap(), h.pop().unwrap(), h.pop().unwrap());

	let ans = a.1 * b.1 * c.1;

	println!("{:?}", ans);
}


pub fn day_1_second(input: String) {
	let mut map = HashMap::new();
	for line in input.lines() {
		let val = line.parse::<i64>().unwrap();
		*map.entry(val).or_insert(0_i64) += 1;
	}

	let mut h = map.into_iter().map(|(k, v)| Reverse((v, k))).collect::<BinaryHeap<_>>();
	let (a, b, c) = (h.pop().unwrap(), h.pop().unwrap(), h.pop().unwrap());

	let ans = a.0.1 * b.0.1 * c.0.1;

	println!("{:?}", ans);
}
use std::{collections::{BTreeSet, HashSet}, usize};

pub fn day_5_first(input: String) {
	let mut ranges = vec![];
	let mut queries = BTreeSet::new();
	let mut min = u64::MAX;
	let mut max = 0;

	let mut l = input.lines();

	while let Some(line) = l.next() {
		if line.is_empty() {
			break
		} else {
			let nums = line.split("-").map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>();
			ranges.push((nums[0], 0));
			ranges.push((nums[1], 1));
			min = min.min(nums[0]).min(nums[1]);
			max = max.max(nums[0]).max(nums[1])
		}
	}

	while let Some(line) = l.next() {
		queries.insert(line.parse::<u64>().unwrap());
	}

	let mut c = 0;
	let mut f1 = u64::MAX;
	let mut f_ranges = vec![];
	ranges.sort_unstable();

	let n = ranges.len();

	for i in 0..n {
		if ranges[i].1 == 0 {
			f1 = f1.min(ranges[i].0);
			c += 1;
		} else {
			c -= 1;
		}

		if c == 0 {
			f_ranges.push((f1, ranges[i].0));
			f1 = u64::MAX;
		}
	}

	let mut ans = 0;

	for (s, e) in f_ranges {
		ans += queries.range(s..=e).count();
	}

	println!("OK: {:?}", ans);
	// println!("OK: {:?}", (min, max))
}

pub fn day_5_second(input: String) {
	let mut ranges = vec![];

	let mut l = input.lines();

	while let Some(line) = l.next() {
		if line.is_empty() {
			break
		} else {
			let nums = line.split("-").map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>();
			ranges.push((nums[0], 0));
			ranges.push((nums[1], 1));
		}
	}


	let mut c = 0;
	let mut f1 = u64::MAX;
	let mut f_ranges = vec![];
	ranges.sort_unstable();

	let n = ranges.len();

	for i in 0..n {
		if ranges[i].1 == 0 {
			f1 = f1.min(ranges[i].0);
			c += 1;
		} else {
			c -= 1;
		}

		if c == 0 {
			f_ranges.push((f1, ranges[i].0));
			f1 = u64::MAX;
		}
	}

	let mut ans = 0;

	for (s, e) in f_ranges {
		ans += (e - s) + 1;
	}

	println!("OK: {:?}", ans);
	// println!("OK: {:?}", (min, max))
}
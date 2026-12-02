use std::collections::HashMap;

pub fn day_2_first(input: String) {
	let line = input.lines().collect::<String>();

	let map = "roygbv".char_indices().map(|x| (x.1, x.0)).collect::<HashMap<_, _>>();

	let mut d = 0;
	let mut p = 0;
	for c in line.chars() {
		let nxt = *map.get(&c).unwrap();

		let mut pp = if nxt > p {nxt} else {nxt + 6};

		d += pp - p;
		p = nxt;
	}

	println!("{}", d);
}

pub fn day_2_second(input: String) {
	let line = input.lines().collect::<String>();
	let mut ans = 0;
	ans += 6 * line.len() as i64;
	ans -= 5;
	println!("{}", ans);
}
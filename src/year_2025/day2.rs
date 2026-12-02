pub fn day_2_first(input: String) {
	let ranges = input.split(",").map(|x| {
		let vals = x.split("-").map(|v| v.parse::<u64>().unwrap()).collect::<Vec<_>>();
		(vals[0], vals[1])
	}).collect::<Vec<_>>();

	let mut ans = 0;
	for range in ranges {
		for i in range.0..=range.1 {
			if is_invalid_id_first(i) {
				ans += i;
			}
		}
	}

	println!("{}", ans);
}

fn is_invalid_id_first(n: u64) -> bool {
	let n = n.to_string();
	let h = n.len()/2;

	n.len() & 1 == 0 && n.chars().zip(n.chars().skip(h)).all(|(x, y)| x == y)
}

pub fn day_2_second(input: String) {
	let ranges = input.split(",").map(|x| {
		let vals = x.split("-").map(|v| v.parse::<u64>().unwrap()).collect::<Vec<_>>();
		(vals[0], vals[1])
	}).collect::<Vec<_>>();

	let mut ans = 0;
	for range in ranges {
		for i in range.0..=range.1 {
			if is_invalid_id_second(i) {
				ans += i;
			}
		}
	}

	println!("{}", ans);
}

fn is_invalid_id_second(n: u64) -> bool {
	let n = n.to_string().chars().collect::<Vec<_>>();
	let h = n.len()/2;
	let l = n.len();

	for i in 1..=h {
		if l % i != 0 {continue}

		let mut comp: &[char] = &[];

		if n.chunks(i).all(|ch| {
			if comp == &[] {
				comp = ch;
				return true
			}

			return comp == ch
		}) {
			return true
		}
	}

	return false

}
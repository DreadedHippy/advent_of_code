use std::collections::HashSet;

pub fn day_7_first(input: String) {
	let grid = input.lines().map(|x| x.chars().collect::<Vec<_>>()).collect::<Vec<_>>();

	let h = grid.len();
	let w = grid[0].len();

	let mut start = 0;
	for j in 0..w {
		if grid[0][j] == 'S' {
			start = j
		}
	}

	let mut positions = vec![HashSet::new(); h];

	for i in 0..h {
		for j in 0..w {
			if grid[i][j] == '^' {
				positions[i].insert(j);
			}
		}
	}

	let mut curr = HashSet::new();
	curr.insert(start);

	let mut ans = 0;

	for i in 0..h {
		let mut next = HashSet::new();

		for &p in &curr {
			if positions[i].contains(&p) {
				ans += 1 as u64;
				next.insert(p-1);
				next.insert(p+1);
			} else {
				next.insert(p);
			}
		}

		curr = next;
	}

	println!("{}", ans);


}


pub fn day_7_second(input: String) {
	let grid = input.lines().map(|x| x.chars().collect::<Vec<_>>()).collect::<Vec<_>>();

	let h = grid.len();
	let w = grid[0].len();

	let mut start = 0;
	for j in 0..w {
		if grid[0][j] == 'S' {
			start = j
		}
	}

	let mut positions = vec![HashSet::new(); h];

	for i in 0..h {
		for j in 0..w {
			if grid[i][j] == '^' {
				positions[i].insert(j);
			}
		}
	}

	let mut curr = HashSet::new();
	curr.insert((start, 1));

	// println!("{:?}", positions);
	// println!("{:?}", curr);

	let mut ans = 0;

	for i in 0..h {
		let mut next = HashSet::new();
		let mut map = vec![0; w];


		for &(p, t) in &curr {
			if positions[i].contains(&p) {
				ans += t as u64;
				next.insert(p-1);
				map[p-1] += t as u64;
				next.insert(p+1);
				map[p+1] += t as u64;
			} else {
				next.insert(p);
				map[p] += t as u64;
			}
		}

		curr = next.into_iter().map(|x| (x, map[x])).collect();
	}

	println!("{}", ans);


}
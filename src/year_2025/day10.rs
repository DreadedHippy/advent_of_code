use std::collections::{HashSet, VecDeque};

pub fn day_10_first(input: String) {
	let lines = input.lines().map(|x| {
		let mut iter = x.split_whitespace().collect::<VecDeque<_>>();

		let mut switches = iter.pop_front().unwrap();
		let mut joltage = iter.pop_back().unwrap();

		let mut buttons = iter;


		let switches = switches.chars().filter(|&x| x == '.' || x =='#').collect::<Vec<_>>();
		let buttons = buttons.iter().map(|b| {
			let n = b.len();

			let nb = b.chars().skip(1).take(n-2).collect::<String>();
			let mut ss = vec!['.'; switches.len()];

			nb.split(",").map(|x| x.parse::<usize>().unwrap()).for_each(|i| {
				ss[i] = '#';
			});

			num_from_symbols(ss)

		}).collect::<Vec<_>>();

		let n = joltage.len();
		let joltage = joltage.chars().skip(1).take(n-2).collect::<String>();
		let joltage = joltage.split(",").map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>();

		(num_from_symbols(switches), buttons, joltage)
	}).collect::<Vec<_>>();


	// println!("{:?}", lines[0]);

	let l = lines.len();

	let mut ans= 0;

	for i in 0..l {
		// println!("{:?}", lines[i]);
		let g = lines[i].0;
		let buttons = &lines[i].1;
		ans += permute(g, buttons.len(), buttons)
	}

	println!("{}", ans);
}

fn num_from_symbols(s: Vec<char>) -> usize {
	let n = s.len();
	let mut v = 0;

	for i in 0..n {
		let j = (n-i)-1;

		v += ((s[i] == '#') as usize) << j
	}

	v
}

fn permute(g: usize, n: usize, buttons: &Vec<usize>) -> usize {
	let n = buttons.len();
	let mut m = usize::MAX;

	for i in 0_usize..(1 << n) {
		let mut x = 0;
		// println!("{:?}", i);

		for j in 0..n {
			if 1 & (i >> j) == 1 {
				x ^= buttons[j];
			}
		}

		if x == g {
			m = m.min(i.count_ones() as usize)
		}
	}

	return m
}

pub fn day_10_second(input: String) {
	let lines = input.lines().map(|x| {
		let mut iter = x.split_whitespace().collect::<VecDeque<_>>();

		let mut switches = iter.pop_front().unwrap();
		let mut joltage = iter.pop_back().unwrap();

		let mut buttons = iter;


		let switches = switches.chars().filter(|&x| x == '.' || x =='#').collect::<Vec<_>>();
		let buttons = buttons.iter().map(|b| {
			let n = b.len();

			let nb = b.chars().skip(1).take(n-2).collect::<String>();
			let mut ss = vec![0; switches.len()];

			nb.split(",").map(|x| x.parse::<usize>().unwrap()).for_each(|i| {
				ss[i] = 1;
			});

			// num_from_symbols(ss)
			ss

		}).collect::<Vec<_>>();

		let n = joltage.len();
		let joltage = joltage.chars().skip(1).take(n-2).collect::<String>();
		let joltage = joltage.split(",").map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>();

		(num_from_symbols(switches), buttons, joltage)
	}).collect::<Vec<_>>();


	// println!("{:?}", lines[0]);

	let l = lines.len();

	let mut ans= 0;

	for i in 0..l {
		// println!("{:?}", lines[i]);
		let functions = &lines[i].1;
		let joltage = &lines[i].2;
		let v = min_press_bfs(functions, joltage);
		println!("V: {}", v);
		ans += v
		// ans += permute(g, buttons.len(), buttons)
	}

	println!("{}", ans);
}

pub fn min_press_bfs(functions: &Vec<Vec<u64>>, joltage: &Vec<u64>) -> usize{
	let mut visited = HashSet::new();

	let mut q = [vec![0_u64; joltage.len()]].into_iter().collect::<VecDeque<_>>();

	let mut cnt = 0;

	while q.len() > 0 {
		let n = q.len();

		for _ in 0..n {
			let c = q.pop_front().unwrap();

			if visited.contains(&c) || !valid_node(n, &c, joltage){
				continue
			} else {
				visited.insert(c.clone());
			}

			if &c == joltage {
				return cnt;
			} else {
				for f in functions {
					let new = f.iter().zip(c.iter()).map(|(f, c)| f + c).collect::<Vec<_>>();

					q.push_back(new);
				}
			}
		}

		cnt += 1;
	}

	return 0
}

fn valid_node(n: usize, node: &Vec<u64>, joltage: &Vec<u64>) -> bool{
	node.iter().zip(joltage.iter()).all(|(&n, &j)| n <= j)
}
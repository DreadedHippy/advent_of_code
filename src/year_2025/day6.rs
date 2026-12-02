pub fn day_6_first(input: String) {
	let lines = input.lines().map(|x| x.to_string()).collect::<Vec<_>>();

	let n = lines.len();

	let mut grid = vec![];

	for i in 0..(n-1) {
		grid.push(lines[i].split_whitespace().map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>());
	}

	let ops = lines[n-1].split_whitespace().collect::<Vec<_>>();

	println!("{:?}", grid);
	println!("{:?}", ops);

	let w = ops.len();
	let mut sum = 0;

	for i in 0..w {
		if ops[i] == "+" {
			let mut c = 0;

			for j in 0..(n-1) {
				c += grid[j][i]
			}
			sum += c;
		} else {
			let mut c = 1;
			for j in 0..(n-1) {
				c *= grid[j][i]
			}
			sum += c;
		}

	}

	println!("{:?}", sum)
}

pub fn day_6_second(input: String) {
	let lines = input.lines().map(|x| x.to_string()).collect::<Vec<_>>();

	let n = lines.len();

	let mut grid = vec![];

	for i in 0..(n-1) {
		grid.push(lines[i].chars().collect::<Vec<_>>());
	}

	let mut ops = lines[n-1].chars().collect::<Vec<_>>();
	ops.push(' ');
	ops.push(' ');

	let mut l = 0;
	let mut ans= 0;
	let w = ops.len();
	
	for r in 1..=w {
		if r < w && ops[r] == ' ' {
			continue
		}
		
		let mut c = if ops[l] == '*' {1} else {0};
		for j in (l..r).rev() {
			let mut val = 0;
			for i in 0..n-1 {
				if grid[i][j] == ' ' {
					continue
				}
				
				val *= 10;
				val += grid[i][j].to_digit(10).unwrap() as u64;
			}
			
			println!("{}", val);
			
			if val == 0 {continue}
			
			if ops[l] == '*' {c *= val} else {c += val}
		}
		println!("{}", ops[l]);
		println!("= {}", c);
		ans += c;
		
		l = r;
	}
	
	println!("{}", ans);
	
	// println!("{:?}", &ops[(w-3)..w]);
	
}
pub fn day_4_first(input: String) {
	let grid = input.lines().map(|x| x.chars().collect::<Vec<_>>())
	.collect::<Vec<_>>();

	let h = grid.len();
	let w = grid[0].len();
	let mut ans = 0;

	

	for i in 0..h {
		for j in 0..w {
			if grid[i][j] != '@' {continue;}
			let mut cnt = 0;

			for d in [[-1, 0], [-1, 1], [0, 1], [1, 1], [1, 0], [1, -1], [0, -1], [-1, -1]] {
				let ii = i as i32 + d[0];
				let jj = j as i32 + d[1];

				if ii < 0 || jj < 0 || ii >= h as i32 || jj >= w as i32 {
					continue;
				}

				if grid[ii as usize][jj as usize] == '@' {
					cnt += 1;
				}
			}

			ans += (cnt < 4) as usize
		}

	}
	println!("{}", ans);
}

pub fn day_4_second(input: String) {
	let mut grid = input.lines().map(|x| x.chars().collect::<Vec<_>>())
	.collect::<Vec<_>>();

	let h = grid.len();
	let w = grid[0].len();
	let mut all = 0;
	
	let mut idxs = vec![];
	
	loop {
		
		let mut ans = 0;
		
		for i in 0..h {
			for j in 0..w {
				if grid[i][j] != '@' {continue;}
				let mut cnt = 0;
				
				for d in [[-1, 0], [-1, 1], [0, 1], [1, 1], [1, 0], [1, -1], [0, -1], [-1, -1]] {
					let ii = i as i32 + d[0];
					let jj = j as i32 + d[1];
					
					if ii < 0 || jj < 0 || ii >= h as i32 || jj >= w as i32 {
						continue;
					}
					
					if grid[ii as usize][jj as usize] == '@' {
						cnt += 1;
					}
				}
				
				if cnt < 4 {
					idxs.push((i, j));
					ans += 1;
				}
			}
		}

		if ans == 0 {
			break
		} else {
			all += ans;
			for (i, j) in idxs {
				grid[i][j] = '.';
			}
			idxs = vec![];
		}
			
	}


	println!("{}", all);
}
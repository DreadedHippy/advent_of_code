use std::collections::{BTreeSet, HashMap};

pub fn day_9_first(input: String) {
	let lines = input.lines().map(|x|
		 x.split(",").map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>()
		).collect::<Vec<_>>();

		let n = lines.len();

		let mut ans = 0;

		

		for i in 0..n {
			for j in (i+1)..n {
				let a = &lines[i];
				let b = &lines[j];
				let d = (a[0].abs_diff(b[0]) + 1) * (a[1].abs_diff(b[1]) + 1);
				ans = ans.max(d)
			}
		}

		println!("{:?}", ans)
}

pub fn day_9_second(input: String) {
	let lines = input.lines().map(|x|
		 x.split(",").map(|x| x.parse::<u64>().unwrap()).collect::<Vec<_>>()
		).collect::<Vec<_>>();

	let n = lines.len();

	let mut mx = 0;
	let mut my = 0;

	let mut xs = vec![];
	let mut ys = vec![];

	for i in 0..n {
		let (x, y) = (lines[i][0], lines[i][1]);
		xs.push(x);
		ys.push(y);
	}

	xs.sort_unstable();
	xs.dedup();
	ys.sort_unstable();
	ys.dedup();

	let mut xmap = HashMap::new();
	let mut ymap = HashMap::new();

	for i in 0..xs.len() {
		xmap.insert(xs[i], i);
	}
	for i in 0..ys.len() {
		ymap.insert(ys[i], i);
	}

	let mut g = vec![vec![-1; ymap.len() + 1]; xmap.len() + 1];

	for i in 0..=n {
		let (ax, ay) = (lines[i % n][0], lines[i%n][1]);
		let (bx, by) = (lines[(i+1)%n][0], lines[(i+1)%n][1]);

		let ax = *xmap.get(&ax).unwrap();
		let bx = *xmap.get(&bx).unwrap();
		let ay = *ymap.get(&ay).unwrap();
		let by = *ymap.get(&by).unwrap();

		if ay == by {
			for x in ax.min(bx)..=ax.max(bx) {
				g[x][ay] = 1;
			}
		} else if ax == bx  {
			for y in ay.min(by)..=ay.max(by) {
				g[ax][y] = 1;
			}
		}

		g[ax][ay] = 1;
		g[bx][by] = 1;
	}

	let mut xlen = g.len() as i32;
	let mut ylen = g[0].len() as i32;
	let mut v = vec![(0, 0), (0, ylen-1), (xlen-1, 0), (xlen-1, ylen-1)];

	while let Some((x, y)) = v.pop() {
		for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
			let xx = dx + x;
			let yy = dy + y;

			if xx >= 0 && xx < xlen && yy >= 0 && yy < ylen && g[xx as usize][yy as usize] == -1 {
				g[xx as usize][yy as usize] = 0;
				v.push((xx, yy));
			}


		}
	}


	
	
	
	let h = g.len();
	let w = g[0].len();

	for i in 1..h {
		for j in 1..w {
			if g[i][j] == -1 {
				g[i][j] = 1;
			}
		}
	}
	
	
	// for row in &g {
	// 	println!("{:?}", row);
	// }
	
	// return;
	
	let mut ans = 0;

	for i in 0..n {
		for j in 0..n {
			let (ix, iy) = (lines[i][0], lines[i][1]);
			let (jx, jy) = (lines[j][0], lines[j][1]);

			let (ax, ay, bx, by) = (ix, iy, jx, jy);

			let ix = *xmap.get(&ix).unwrap();
			let jx = *xmap.get(&jx).unwrap();
			let iy = *ymap.get(&iy).unwrap();
			let jy = *ymap.get(&jy).unwrap();

			if valid_pair(ix, iy, jx, jy, &g) {
				let d = (ax.abs_diff(bx) + 1) * (ay.abs_diff(by) + 1);
				ans = ans.max(d)
			}

		}
	}

	println!("OK: {}", ans);
}

fn valid_pair(ix: usize, iy: usize, jx: usize, jy: usize, grid: &Vec<Vec<i32>>) -> bool {

	for i in ix.min(jx)..=(ix.max(jx)) {
		for j in iy.min(jy)..=(iy.max(jy)) {
			if grid[i][j] != 1 {
				return false
			}
		}
	}

	return true;
}
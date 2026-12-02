use std::{collections::HashMap, process::ChildStdout};

pub fn day_8_first(input: String) {
	let l = input.lines().map(
		|x|
		x.split(",").map(|x| x.parse::<i64>().unwrap()).collect::<Vec<_>>()
	).collect::<Vec<_>>();

	let mut dsu = Dsu::new(l.len());

	let n = l.len();

	let mut dist = vec![];

	for i in 0..n {
		for j in (i+1)..n {
			let a = l[i].clone();
			let b = l[j].clone();

			let x = (a[0] - b[0]) * (a[0] - b[0]);
			let y = (a[1] - b[1]) * (a[1] - b[1]);
			let z = (a[2] - b[2]) * (a[2] - b[2]);

			let d = (x + y + z);

			dist.push((i, j, d));
		}
	}

	
	dist.sort_unstable_by(|a, b| a.2.cmp(&b.2));

	println!("{:?}", &dist[0..10]);
	
	println!("DUSTED");

	let mut c = 0;

	for (i, j, d) in dist {
		if dsu.join(i, j) {
			c += 1;
		}

		if c >= 999 {
			println!("X: {}", l[i][0] * l[j][0]);
			break
		}
	}

	println!("{:?}", c);



}

pub struct Dsu {
	parents: Vec<usize>
}

impl Dsu {
	pub fn new(x: usize) -> Self {
		Self {
			parents: (0..x).collect::<Vec<_>>()
		}
	}

	pub fn parent(&mut self, i: usize) -> usize {
		let mut p = i;
		while self.parents[p] != p {
			p = self.parents[p]
		}
		self.parents[i] = p;

		return self.parents[i];
	}

	pub fn join(&mut self, a: usize, b: usize) -> bool {
		let p = self.parent(a);
		let q = self.parent(b);

		if p == q {
			return false
		}

		self.parents[p] = p.min(q);
		self.parents[q] = p.min(q);

		return true;
	}
}
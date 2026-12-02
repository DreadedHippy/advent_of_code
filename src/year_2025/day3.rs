use std::{cmp::Reverse, collections::{BTreeSet, BinaryHeap}};

pub fn day_3_first(input: String) {
	let rows = input.lines().map(|x| x.to_string()).collect::<Vec<_>>();

	let mut sum = 0;

	for row in rows {
		println!("{:?}", row);
		let mut m1 = 0;
		let mut m2 = 0;

		let mut lsf = 0;
		let mut ln = 0;

		let mut a = 0;
		let n = row.len();
		let row = row.chars().map(|x| x.to_digit(10).unwrap()).collect::<Vec<_>>();

		let mut pmax = vec![0; n];
		let mut smax = vec![0; n];

		pmax[0] = row[0];
		smax[n-1] = row[n-1];


		for i in 1..n {
			pmax[i] = row[i].max(pmax[i-1]);
			let j = (n-1) - i;
			smax[j] = row[j].max(smax[j+1])
		
		
		}

		let mut ans = 0;

		for i in 1..n {
			ans = ans.max((pmax[i-1] * 10) + smax[i]);
		}

		sum += ans;
	}

	println!("{}", sum)
}


pub fn day_3_second(input: String) {
	let rows = input.lines().map(|x| x.to_string()).collect::<Vec<_>>();

	let mut sum = 0;

	for row in rows {
		println!("{}", row);

		let mut row = row.chars().map(| x| x.to_digit(10).unwrap() as u64).collect::<Vec<_>>();

		let n = row.len();
		let mut ans = 0;
		let mut l = 0;
		let st = SegTree::new(&row);

		for r in ((n-12)..n) {
			let v = st.query(l, r);
			ans *= 10;
			ans += v.0;
			l = v.1 + 1;
		}

		sum += ans;
		println!("{}", ans);
	}

	println!("{}", sum)
}

pub struct SegTree {
	left: Option<Box<SegTree>>,
	right: Option<Box<SegTree>>,
	value: (u64, usize),
	range: (usize, usize)
}

impl SegTree {
	pub fn new(a: &Vec<u64>) -> Self {
		let n = a.len();
		Self::build(0, n-1, a)

	}

	pub fn build(l: usize, r: usize, a: &Vec<u64>) -> Self {
		if l == r {
			return Self {
				left: None,
				right: None,
				value: (a[l], l),
				range: (l, r)
			}
		} else {
			let h = (l + r) >> 1;
			let lc = Self::build(l, h, a);
			let rc = Self::build(h+1, r, a);

			let own_val = Self::compare(lc.value, rc.value);

			Self { left: Some(Box::new(lc)), right: Some(Box::new(rc)), value: own_val, range: (l, r) }
		}
	}

	pub fn compare(a: (u64, usize), b: (u64, usize)) -> (u64, usize) {
		if a.0 > b.0 {
			a
		} else if b.0 > a.0 {
			b
		} else {
			(a.0, a.1.min(b.1))
		}
	}

	pub fn query(&self, l: usize, r: usize) -> (u64, usize) {
		let (start, end) = self.range;

		if start > r || end < l {
			return (0, 0)
		} else if l <= start && end <= r {
			return self.value
		} else {
			let lv = self.left.as_ref().map(|lc| lc.query(l, r)).unwrap();
			let rv = self.right.as_ref().map(|rc| rc.query(l, r)).unwrap();

			return Self::compare(lv, rv)
		}
	}
}
pub fn day_1_first(input: String) {
	let lines = input.lines()
	.map(|x| {
		let mut ch = x.chars();

		let dir = ch.next().unwrap();

		let mut num = 0;

		for ch in ch {
			num *= 10;
			num += ch.to_digit(10).unwrap() as i32;
		}

		(dir, num)
	})
	.collect::<Vec<_>>();

	let mut dial = 50;
	let mut password = 0;

	for (dir, num) in lines {
		if dir == 'L' {
			dial -= num;
		} else {
			dial += num;
		}

		dial = dial.rem_euclid(100);

		if dial == 0 {
			password += 1;
		}
	}

	println!("{}", password);
}

pub fn day_1_second(input: String) {
	let lines = input.lines()
	.map(|x| {
		let mut ch = x.chars();

		let dir = ch.next().unwrap();

		let mut num = 0;

		for ch in ch {
			num *= 10;
			num += ch.to_digit(10).unwrap() as i32;
		}

		(dir, num)
	})
	.collect::<Vec<_>>();

	let mut dial: i32 = 50;
	let mut password = 0;

	for (dir, num) in lines {
		if dir == 'L' {
			for _ in 0..num {
				dial -= 1;
				dial = dial.rem_euclid(100);
				if dial == 0 {
					password += 1;
				}
			}
		} else {
			for _ in 0..num {
				dial += 1;
				dial = dial.rem_euclid(100);
				if dial == 0 {
					password += 1;
				}
			}
		}

	}

	println!("{}", password);
}
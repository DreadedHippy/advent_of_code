use std::{collections::{HashMap, HashSet, VecDeque}, path};

pub fn day_11_first(input: String) {
	let graph = input.lines().map(
		|x| {
			let mut iter = x.split(":");
			let from = iter.next().unwrap();
			let to = iter.next().unwrap();

			let to = to.split_whitespace().collect::<Vec<_>>();

			(from, to)
		}
	).collect::<HashMap<_, _>>();

	// bfs_graph( "&graph);

}

pub fn calc_ind(src: &str, graph: &HashMap<&str, Vec<&str>>, end: &str) -> HashMap<String, i32> {
	// calc indegrees
	let mut ind = HashMap::new();

	let mut q = VecDeque::new();
	let mut visited = HashSet::new();

	q.push_back(src);
	ind.insert(src.to_string(), 0);

	while q.len() > 0 {
		let n = q.len();

		for _ in 0..n {
			let node = q.pop_front().unwrap();

			if visited.contains(&node) {continue}
			visited.insert(node);

			for ch in graph.get(&node).unwrap_or(&vec![]) {
				*ind.entry(ch.to_string()).or_insert(0) += 1;
				q.push_back(ch);
			}
		}
	}

	ind
}

pub fn bfs_graph(start: &str, graph: &HashMap<&str, Vec<&str>>, end: &str) -> u128 {
	let mut q = VecDeque::new();
	q.push_back(start);
	let mut vals = HashMap::new();
	vals.insert(start, 1_u128);

	let mut visited = HashSet::new();
	let mut ind = calc_ind(start, graph, end);


	// println!("{:?}", ind);

	while q.len() > 0 {
		// println!("{:?}", q);
		let n = q.len();

		for _ in 0..n {
			let node = q.pop_front().unwrap();

			if node == end || !visited.insert(node) {continue}

			for &ch in graph.get(&node).unwrap_or(&vec![]) {
				let add = *vals.get(&node).unwrap();
				// println!("{:?}", (add, ch));
				*vals.entry(ch).or_insert(0) += add;

				if let Some(x) = ind.get_mut(ch) {*x -= 1}

				if *ind.get(ch).unwrap_or(&i32::MAX) == 0 {
					q.push_back(ch);
				}
			}
		}
	}

	return *vals.get(&end).unwrap_or(&0)

}

pub fn day_11_second(input: String) {
	let graph = input.lines().map(
		|x| {
			let mut iter = x.split(":");
			let from = iter.next().unwrap();
			let to = iter.next().unwrap();

			let to = to.split_whitespace().collect::<Vec<_>>();

			(from, to)
		}
	).collect::<HashMap<_, _>>();


	// let mut visited = HashSet::new();
	// dfs_graph("svr", &graph, &mut visited, &mut paths);
	let mut svr_dac = bfs_graph("svr", &graph, "dac");
	println!("svr_dac: {}", svr_dac);
	let mut svr_fft = bfs_graph("svr", &graph, "fft");
	println!("svr_fft: {}", svr_fft);
	let mut dac_fft = bfs_graph("dac", &graph, "fft");
	println!("dac_fft: {}", dac_fft);
	let mut fft_dac = bfs_graph("fft", &graph, "dac");
	println!("fft_dac: {}", fft_dac);
	let mut dac_out = bfs_graph("dac", &graph, "out");
	println!("dac_out: {}", dac_out);
	let mut fft_out = bfs_graph("fft", &graph, "out");
	println!("fft_out: {}", fft_out);
	let mut svr_out = bfs_graph("svr", &graph, "out");
	println!("svr_out: {}", svr_out);

	// // let mut dac_fft = bfs_graph("fft", &graph, "dac");
	// // let mut dsc_fft bfs_graph("svr", &graph, "dac");
	// let mut svr_fft = bfs_graph("svr", &graph, "fft");
	// let mut dac_out =  bfs_graph("dac", &graph, "out");
	// // let mut dsc_fft bfs_graph("out", &graph, "out");


	println!("{:?}", (svr_fft * fft_dac * dac_out) + (svr_dac * dac_fft * fft_out));

	// let mut visited = HashSet::new();
	// let mut paths = 0;
	// dfs_graph("svr", &graph, &mut visited, &mut paths);

	// println!("{}", paths)

}



pub fn dfs_graph(node: &str, graph: &HashMap<&str, Vec<&str>>, visited: &mut HashSet<String>, paths: &mut u64) {
	if node == "out" {
		if visited.contains("dac") && visited.contains("fft") {
			*paths += 1;
		}
		return

	}


	if visited.contains(&node.to_string()) {
		println!("Loop detected: node");
		return
	}

	visited.insert(node.to_string());


	println!("Node {}", node);
	for &ch in graph.get(&node).unwrap() {
		if !visited.contains(ch) {
			dfs_graph(ch, graph, visited, paths);
		}
	}

	visited.remove(node);
}


pub fn bfs_graph_part2(start: &str, graph: &HashMap<&str, Vec<&str>>, end: &str) -> u64 {
	let mut q = VecDeque::new();
	q.push_back(start);
	let mut vals = HashMap::new();
	let mut seen_dac = HashMap::new();
	let mut seen_fft = HashMap::new();
	vals.insert(start, 0);
	seen_dac.insert(start, false);
	seen_fft.insert(start, false);


	let mut visited = HashSet::new();

	while q.len() > 0 {
		// println!("{:?}", q);
		let n = q.len();

		for _ in 0..n {
			let node = q.pop_front().unwrap();

			if node == end || !visited.insert(node) {continue}

			if node == "fft" {seen_fft.insert(node, true);}
			if node == "dac" {seen_dac.insert(node, true);}

			if *seen_fft.get(&node).unwrap_or(&false) && *seen_dac.get(&node).unwrap_or(&false) {
				if *vals.get(&node).unwrap_or(&0) == 0 {
					vals.insert(node, 1);
				}
			}

			for &ch in graph.get(&node).unwrap_or(&vec![]) {
				q.push_back(ch);
				let add = *vals.get(&node).unwrap();
				// println!("{:?}", (add, ch));
				*vals.entry(ch).or_insert(0) += add;

			}
		}
	}

	return *vals.get(&end).unwrap_or(&0)

}
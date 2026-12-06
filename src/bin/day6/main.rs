use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::Path,
};

fn main() {
    let input_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let input = fs::read_to_string(&input_file).expect("failed to read input.txt");

    println!("Part1 {}", solve_part1(&input));
    println!(
        "Part2 {:?}",
        solve_part2(&input, [(47, 30), (29, 59), (56, 35)], 2026)
    );
}

fn build_graph(inp: &str) -> HashMap<i32, Vec<i32>> {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for l in inp.lines() {
        let (from, to) = l
            .split_once('-')
            .map(|(f, t)| {
                (
                    f.parse::<i32>().unwrap(),
                    t.split(',')
                        .map(|v| v.parse::<i32>().unwrap())
                        .collect::<Vec<i32>>(),
                )
            })
            .unwrap();

        for v in &to {
            graph.entry(*v).or_default().push(from);
        }
        graph.entry(from).or_default().extend(to);
    }
    graph
}

fn solve_part2(inp: &str, [p1, p2, p3]: [(i32, i32); 3], target: i32) -> (i32, i32) {
    let graph = build_graph(inp);

    fn get_shortest_dist(graph: &HashMap<i32, Vec<i32>>, from: i32, to: i32) -> i32 {
        let mut deque = vec![from];

        let mut dist = 0;
        let mut visited = HashSet::new();
        let mut new_layer = Vec::new();
        while !deque.is_empty() {
            for c in deque.drain(..) {
                if !visited.insert(c) {
                    continue;
                }
                if c == to {
                    return dist;
                }
                if let Some(neighbors) = graph.get(&c) {
                    new_layer.extend(neighbors.iter().copied());
                }
            }
            std::mem::swap(&mut deque, &mut new_layer);
            dist += 1;
        }
        dist
    }

    fn manhattan_2d(from: (i32, i32), to: (i32, i32)) -> i32 {
        (to.0 - from.0).abs() + (to.1 - from.1).abs()
    }

    fn find_coords_by_dist(known: &[((i32, i32), i32)], target_sum: i32) -> Option<(i32, i32)> {
        let (&((firstx, firsty), dist), rest) = known.split_first()?;
        for dy in 0..=dist {
            let dx = dist - dy;
            for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let candidate = (firstx + sx * dx, firsty + sy * dy);
                if candidate.0 + candidate.1 != target_sum {
                    continue;
                }

                if rest
                    .iter()
                    .all(|&(coord, d)| manhattan_2d(candidate, coord) == d)
                {
                    return Some(candidate);
                }
            }
        }

        None
    }

    // Sorry, I have no time to calculate it more efficiently
    let d1 = get_shortest_dist(&graph, 1, target);
    let d2 = get_shortest_dist(&graph, 2, target);
    let d3 = get_shortest_dist(&graph, 3, target);

    let p1_sum = p1.0 + p1.1;
    let p2_sum = p2.0 + p2.1;
    for (k, v) in &graph {
        if v.len() == 2 {
            // Sorry, I have no time to calculate it more efficiently [2]
            let cd1 = get_shortest_dist(&graph, 1, *k);
            let cd2 = get_shortest_dist(&graph, 2, *k);

            if cd2 - cd1 != p2_sum - p1_sum {
                continue;
            }

            let d4 = get_shortest_dist(&graph, *k, target);
            let target_sum = p1_sum + d4 - cd1;
            if let Some(res) = find_coords_by_dist(&[(p1, d1), (p2, d2), (p3, d3)], target_sum) {
                return res;
            }
        }
    }

    (0, 0)
}

fn solve_part1(inp: &str) -> i32 {
    let mut queue = VecDeque::new();
    let mut graph = build_graph(inp);

    for (&k, v) in &graph {
        if v.len() == 2 {
            queue.push_back(k);
            if queue.len() == 4 {
                break;
            }
        }
    }

    while graph.len() > 1 {
        let front = queue.pop_front().unwrap();
        if let Some(entry) = graph.remove(&front) {
            queue.extend(entry);
        }
    }

    *graph.iter().next().unwrap().0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_example() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(6, solve_part1(input));
        assert_eq!(
            (12, 22),
            solve_part2(input, [(11, 20), (10, 22), (12, 20)], 7)
        );
    }
}

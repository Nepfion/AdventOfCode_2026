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

fn solve_part2(inp: &str, known_coords: [(i32, i32); 3], target: i32) -> (i32, i32) {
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

    println!("1->2026: {}", get_shortest_dist(&graph, 1, target));
    println!("2->2026: {}", get_shortest_dist(&graph, 2, target));
    println!("3->2026: {}", get_shortest_dist(&graph, 3, target));
    println!("{}", graph.len());

    // Sorry, I have no time to calculate it more efficiently
    let d1 = get_shortest_dist(&graph, 1, target);
    let d2 = get_shortest_dist(&graph, 2, target);
    let d3 = get_shortest_dist(&graph, 3, target);
    for (k, v) in &graph {
        if v.len() == 2 {
            // Sorry, I have no time to calculate it more efficiently [2]
            let cd1 = get_shortest_dist(&graph, 1, *k);
            let cd2 = get_shortest_dist(&graph, 2, *k);
            let cd3 = get_shortest_dist(&graph, 3, *k);
            let mut corner: (i32, (i32, i32)) = (0, (0, 0));

            'corner_search: for dy in 0..=cd1 {
                let dx = cd1 - dy;
                for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    let candidate = (known_coords[0].0 + sx * dx, known_coords[0].1 + sy * dy);
                    if manhattan_2d(candidate, known_coords[1]) == cd2
                        && manhattan_2d(candidate, known_coords[2]) == cd3
                    {
                        corner = (*k, candidate);
                        break 'corner_search;
                    }
                }
            }
            let d4 = get_shortest_dist(&graph, corner.0, target);

            let mut result_candidate: Option<(i32, i32)> = None;
            'try_corner: for dy in 0..=d1 {
                let dx = d1 - dy;
                for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    let candidate = (known_coords[0].0 + sx * dx, known_coords[0].1 + sy * dy);
                    if manhattan_2d(candidate, known_coords[1]) == d2
                        && manhattan_2d(candidate, known_coords[2]) == d3
                        && manhattan_2d(candidate, corner.1) == d4
                    {
                        if result_candidate.is_none() {
                            result_candidate = Some(candidate);
                        } else {
                            result_candidate = None;
                            break 'try_corner;
                        }
                    }
                }
            }

            if let Some(res) = result_candidate {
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

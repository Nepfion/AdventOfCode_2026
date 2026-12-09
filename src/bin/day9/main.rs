use std::{
    collections::{HashSet, VecDeque},
    fs,
    path::Path,
};

fn main() {
    let input_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let input = fs::read_to_string(&input_file).expect("failed to read input.txt");

    println!("Part 1: {}", solve(&input, false).0);
    println!("Part 2: {}", solve(&input, true).0);
}

fn connect(grid: &[Vec<u8>], x: usize, y: usize) -> u8 {
    if grid[y][x] != 0b1111 {
        return 0b1111;
    }
    let mut res: Option<u8> = None;

    if grid[y - 1][x] != 0b1111 && (grid[y - 1][x] & 0b0001) != 0 {
        if grid[y + 1][x] != 0b1111 && (grid[y + 1][x] & 0b0010) != 0 {
            return 0b0011;
        }
        if grid[y][x - 1] != 0b1111 && (grid[y][x - 1] & 0b0100) != 0 {
            return 0b1010;
        }
        if grid[y][x + 1] != 0b1111 && (grid[y][x + 1] & 0b1000) != 0 {
            return 0b0110;
        }
    }

    if grid[y + 1][x] != 0b1111 && (grid[y + 1][x] & 0b0010) != 0 {
        if grid[y][x - 1] != 0b1111 && (grid[y][x - 1] & 0b0100) != 0 {
            return 0b1001;
        }
        if grid[y][x + 1] != 0b1111 && (grid[y][x + 1] & 0b1000) != 0 {
            return 0b0101;
        }
    }

    if grid[y][x - 1] != 0b1111
        && (grid[y][x - 1] & 0b0100) != 0
        && grid[y][x + 1] != 0b1111
        && (grid[y][x + 1] & 0b1000) != 0
    {
        return 0b1100;
    }

    if ((grid[y - 1][x] & 0b0001) | (grid[y + 1][x] & 0b0010)) == 0b0011 {
        res = Some(0b0011);
    }

    if ((grid[y][x - 1] & 0b0100) | (grid[y][x + 1] & 0b1000)) == 0b1100 {
        if res.is_some() {
            return 0b1111;
        }
        res = Some(0b1100);
    }

    if ((grid[y - 1][x] & 0b0001) | (grid[y][x - 1] & 0b0100)) == 0b0101 {
        if res.is_some() {
            return 0b1111;
        }
        res = Some(0b1010);
    }

    if ((grid[y - 1][x] & 0b0001) | (grid[y][x + 1] & 0b1000)) == 0b1001 {
        if res.is_some() {
            return 0b1111;
        }
        res = Some(0b0110);
    }

    if ((grid[y + 1][x] & 0b0010) | (grid[y][x - 1] & 0b0100)) == 0b0110 {
        if res.is_some() {
            return 0b1111;
        }
        res = Some(0b1001);
    }
    if ((grid[y + 1][x] & 0b0010) | (grid[y][x + 1] & 0b1000)) == 0b1010 {
        if res.is_some() {
            return 0b1111;
        }
        res = Some(0b0101);
    }

    res.unwrap_or(0b1111)
}

struct Map {
    data: Vec<Vec<u8>>,
    obstacles_count: usize,
    unknown_count: usize,
}

fn parse_map(input: &str) -> Map {
    let mut data: Vec<Vec<u8>> = Vec::new();
    let mut obstacles_count: usize = 0;
    let mut unknown_count: usize = 0;

    let width = input.lines().next().unwrap().chars().count();
    data.push(vec![0b0000; width + 2]);
    for l in input.lines() {
        let mut bit_line = Vec::new();
        bit_line.push(0b0000);
        for c in l.chars() {
            bit_line.push(match c {
                '.' => {
                    unknown_count += 1;
                    0b1111
                }
                '#' => {
                    obstacles_count += 1;
                    0b0000
                }
                '-' => 0b1100,
                '|' => 0b0011,
                'F' => 0b0101,
                '7' => 0b1001,
                'L' => 0b0110,
                'J' => 0b1010,
                _ => panic!("unknown symbol"),
            });
        }
        bit_line.push(0b0000);
        data.push(bit_line);
    }
    data.push(vec![0b0000; width + 2]);
    Map {
        data,
        obstacles_count,
        unknown_count,
    }
}

fn get_cost(trace: u8, x: usize, y: usize) -> usize {
    let basecost = match trace {
        0b0011 => 2,
        0b1100 => 3,
        0b0101 => 5,
        0b1001 => 7,
        0b0110 => 11,
        0b1010 => 13,
        _ => 0,
    };

    basecost * (1 + y + 1000 * x)
}

fn get_map_as_string(map: &[Vec<u8>]) -> String {
    let mut result = String::new();
    for y in 1..(map.len() - 1) {
        for x in 1..(map[0].len() - 1) {
            result.push(match map[y][x] {
                0b1111 => '.',
                0b0000 => '#',
                0b1100 => '-',
                0b0011 => '|',
                0b0101 => 'F',
                0b1001 => '7',
                0b0110 => 'L',
                0b1010 => 'J',
                _ => panic!("unknown symbol"),
            });
        }
        result.push('\n');
    }
    result.pop();
    result
}

fn prefill_map(map: &mut [Vec<u8>]) {
    let mut filled = true;
    while filled {
        filled = false;
        for y in 1..(map.len() - 1) {
            for x in 1..(map[0].len() - 1) {
                if map[y][x] == 0b0000 {
                    continue;
                }

                let c = connect(map, x, y);
                if c != 0b1111 {
                    map[y][x] = c;
                    filled = true;
                }
            }
        }
    }
}

fn fits(grid: &mut [Vec<u8>], obstacle_count: usize, candidate: u8, x: usize, y: usize) -> bool {
    let matches: bool = match candidate {
        0b1100 => {
            (grid[y][x - 1] & 0b0100) == 0
                || (grid[y][x + 1] & 0b1000) == 0
                || (grid[y - 1][x] != 0b1111 && (grid[y - 1][x] & 0b0001) != 0)
                || (grid[y + 1][x] != 0b1111 && (grid[y + 1][x] & 0b0010) != 0)
        }
        0b0011 => {
            (grid[y - 1][x] & 0b0001) == 0
                || (grid[y + 1][x] & 0b0010) == 0
                || (grid[y][x - 1] != 0b1111 && (grid[y][x - 1] & 0b0100) != 0)
                || (grid[y][x + 1] != 0b1111 && (grid[y][x + 1] & 0b1000) != 0)
        }
        0b0101 => {
            (grid[y - 1][x] != 0b1111 && (grid[y - 1][x] & 0b0001) != 0)
                || (grid[y + 1][x] & 0b0010) == 0
                || (grid[y][x + 1] & 0b1000) == 0
                || (grid[y][x - 1] != 0b1111 && (grid[y][x - 1] & 0b0100) != 0)
        }
        0b1001 => {
            (grid[y - 1][x] != 0b1111 && (grid[y - 1][x] & 0b0001) != 0)
                || (grid[y + 1][x] & 0b0010) == 0
                || (grid[y][x + 1] != 0b1111 && (grid[y][x + 1] & 0b1000) != 0)
                || (grid[y][x - 1] & 0b0100) == 0
        }
        0b0110 => {
            (grid[y - 1][x] & 0b0001) == 0
                || (grid[y + 1][x] != 0b1111 && (grid[y + 1][x] & 0b0010) != 0)
                || (grid[y][x - 1] != 0b1111 && (grid[y][x - 1] & 0b0100) != 0)
                || (grid[y][x + 1] & 0b1000) == 0
        }
        0b1010 => {
            (grid[y - 1][x] & 0b0001) == 0
                || (grid[y + 1][x] != 0b1111 && (grid[y + 1][x] & 0b0010) != 0)
                || (grid[y][x - 1] & 0b0100) == 0
                || (grid[y][x + 1] != 0b1111 && (grid[y][x + 1] & 0b1000) != 0)
        }
        _ => panic!(),
    };

    if matches {
        return false;
    }

    grid[y][x] = candidate;
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((y, x));

    while let Some((y, x)) = queue.pop_front() {
        if visited.contains(&(y, x)) {
            continue;
        }
        match grid[y][x] {
            0b1111 => return true,
            0b0000 => continue,
            0b1100 => {
                queue.push_back((y, x - 1));
                queue.push_back((y, x + 1));
            }
            0b0011 => {
                queue.push_back((y - 1, x));
                queue.push_back((y + 1, x));
            }
            0b0101 => {
                queue.push_back((y, x + 1));
                queue.push_back((y + 1, x));
            }
            0b1001 => {
                queue.push_back((y, x - 1));
                queue.push_back((y + 1, x));
            }
            0b0110 => {
                queue.push_back((y - 1, x));
                queue.push_back((y, x + 1));
            }
            0b1010 => {
                queue.push_back((y - 1, x));
                queue.push_back((y, x - 1));
            }
            _ => panic!("unknown symbol"),
        }
        visited.insert((y, x));
    }

    grid[y][x] = 0b1111;
    visited.len() == ((grid.len() - 2) * (grid[0].len() - 2) - obstacle_count)
}

fn fill_map_slow(map: &mut Map, start_x: usize, start_y: usize) -> bool {
    for y in start_y..(map.data.len() - 1) {
        let first_x = if y == start_y { start_x } else { 1 };
        for x in first_x..(map.data[0].len() - 1) {
            if map.data[y][x] != 0b1111 {
                continue;
            }

            for candidate in [0b1100, 0b0011, 0b0101, 0b1001, 0b0110, 0b1010] {
                if fits(&mut map.data, map.obstacles_count, candidate, x, y) {
                    map.data[y][x] = candidate;
                    if fill_map_slow(map, x + 1, y) {
                        return true;
                    }
                    map.data[y][x] = 0b1111;
                }
            }

            if map.data[y][x] == 0b1111 {
                return false;
            }
        }
    }

    check_single_loop(map)
}

fn check_single_loop(map: &mut Map) -> bool {
    let mut start_x = 0;
    let mut start_y = 0;
    'outer: for y in 1..(map.data.len() - 1) {
        for x in 1..(map.data[0].len() - 1) {
            if map.data[y][x] != 0b0000 {
                start_x = x;
                start_y = y;
                break 'outer;
            }
        }
    }

    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start_y, start_x));

    while let Some((y, x)) = queue.pop_front() {
        if visited.contains(&(y, x)) {
            continue;
        }
        match map.data[y][x] {
            0b1111 => continue,
            0b0000 => continue,
            0b1100 => {
                queue.push_back((y, x - 1));
                queue.push_back((y, x + 1));
            }
            0b0011 => {
                queue.push_back((y - 1, x));
                queue.push_back((y + 1, x));
            }
            0b0101 => {
                queue.push_back((y, x + 1));
                queue.push_back((y + 1, x));
            }
            0b1001 => {
                queue.push_back((y, x - 1));
                queue.push_back((y + 1, x));
            }
            0b0110 => {
                queue.push_back((y - 1, x));
                queue.push_back((y, x + 1));
            }
            0b1010 => {
                queue.push_back((y - 1, x));
                queue.push_back((y, x - 1));
            }
            _ => panic!("unknown symbol"),
        }
        visited.insert((y, x));
    }

    visited.len() == ((map.data.len() - 2) * (map.data[0].len() - 2) - map.obstacles_count)
}

fn solve(input: &str, full: bool) -> (usize, Vec<Vec<u8>>) {
    let mut map = parse_map(input);

    prefill_map(&mut map.data);
    if full {
        assert!(fill_map_slow(&mut map, 1, 1));
    }

    let mut cost = 0;
    for y in 1..(map.data.len() - 1) {
        for x in 1..(map.data[0].len() - 1) {
            cost += get_cost(map.data[y][x], x - 1, y - 1);
        }
    }

    (cost, map.data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aux() {
        assert_eq!(7, get_cost(0b1001, 0, 0));
        assert_eq!(26338, get_cost(0b1010, 2, 25));
        let ex1 = "...#..
......
F...F.
L..7..
......
...#..";

        let ex1_filled = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
        let (_, map) = solve(ex1, false);
        assert_eq!(ex1_filled, get_map_as_string(&map));

        let ex1_filled = "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

        assert_eq!(ex1_filled, get_map_as_string(&solve(ex1, true).1));
    }

    #[test]
    fn aoc_examples() {
        let ex1 = "...#..
......
F...F.
L..7..
......
...#..";

        assert_eq!(290521, solve(ex1, false).0);
        assert_eq!(662985, solve(ex1, true).0);

        let ex2 = "F-7
|#|
L-J";
        assert_eq!(50104, solve(ex2, false).0);
        assert_eq!(50104, solve(ex2, true).0);

        let ex3 = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let ex3_filled = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";
        assert_eq!(ex3_filled, get_map_as_string(&solve(ex3, false).1));
        assert_eq!(1853455, solve(ex3, false).0);
        assert_eq!(2663193, solve(ex3, true).0);
    }
}

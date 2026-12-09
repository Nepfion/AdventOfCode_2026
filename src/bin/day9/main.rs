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

struct Wire {
    symbol: char,
    topo: u8,
    base_cost: usize,
}

impl Wire {
    const fn new(symbol: char, topo: u8, base_cost: usize) -> Self {
        Self {
            symbol,
            topo,
            base_cost,
        }
    }
}

fn get_cost(topo: u8, x: usize, y: usize) -> usize {
    let base_cost = WIRES.iter().find(|w| topo == w.topo).unwrap().base_cost;
    base_cost * (1 + y + 1000 * x)
}

#[rustfmt::skip]
mod consts {
    pub const DOWN: u8     = 0b0001;
    pub const UP: u8       = 0b0010;
    pub const RIGHT: u8    = 0b0100;
    pub const LEFT: u8     = 0b1000;
    pub const OBSTACLE: u8 = 0b0000;
    pub const UNKNOWN: u8  = UP | DOWN | LEFT | RIGHT;
}
pub use consts::*;

const WIRES: [Wire; 8] = [
    Wire::new('#', OBSTACLE, 0),
    Wire::new('.', UNKNOWN, 0),
    Wire::new('-', LEFT | RIGHT, 3),
    Wire::new('|', UP | DOWN, 2),
    Wire::new('F', DOWN | RIGHT, 5),
    Wire::new('7', DOWN | LEFT, 7),
    Wire::new('L', UP | RIGHT, 11),
    Wire::new('J', UP | LEFT, 13),
];

struct Map {
    data: Vec<Vec<u8>>,
}

impl Map {
    fn new(input: &str) -> Self {
        let width = input.lines().next().unwrap().chars().count();
        let mut data = vec![vec![OBSTACLE; width + 2]];
        for l in input.lines() {
            let mut row = vec![OBSTACLE];
            for c in l.chars() {
                row.push(
                    WIRES
                        .iter()
                        .find(|w| w.symbol == c)
                        .expect("unknown symbol")
                        .topo,
                );
            }
            row.push(OBSTACLE);
            data.push(row);
        }
        data.push(vec![OBSTACLE; width + 2]);
        Self { data }
    }
}

#[cfg(test)]
fn get_map_as_string(map: &[Vec<u8>]) -> String {
    let mut result = String::new();
    for y in 1..(map.len() - 1) {
        for x in 1..(map[0].len() - 1) {
            result.push(
                WIRES
                    .iter()
                    .find(|w| w.topo == map[y][x])
                    .expect("unknown topo")
                    .symbol,
            );
        }
        result.push('\n');
    }
    result.pop();
    result
}

struct Connections {
    required: u8,
    possible: u8,
}

struct Topo {
    outgoing: u8,
    incoming: u8,
    pos: (usize, usize),
}

impl Connections {
    fn allowed(&self, topo: u8) -> bool {
        topo & self.required == self.required && topo & self.possible == topo
    }

    fn at(grid: &[Vec<u8>], x: usize, y: usize) -> Self {
        let mut possible: u8 = 0;
        let mut required: u8 = 0;
        for Topo {
            outgoing,
            incoming,
            pos: (x, y),
        } in get_neighbors(x, y)
        {
            let neighbor = grid[y][x];
            if neighbor == UNKNOWN {
                possible |= outgoing;
            } else if neighbor & incoming != 0 {
                required |= outgoing;
                possible |= outgoing;
            }
        }
        Self { required, possible }
    }

    fn forced(&self) -> Option<u8> {
        if self.required.count_ones() == 2 {
            Some(self.required)
        } else if self.possible.count_ones() == 2 {
            Some(self.possible)
        } else {
            None
        }
    }
}

fn get_neighbors(x: usize, y: usize) -> [Topo; 4] {
    [
        Topo {
            outgoing: UP,
            incoming: DOWN,
            pos: (x, y - 1),
        },
        Topo {
            outgoing: DOWN,
            incoming: UP,
            pos: (x, y + 1),
        },
        Topo {
            outgoing: LEFT,
            incoming: RIGHT,
            pos: (x - 1, y),
        },
        Topo {
            outgoing: RIGHT,
            incoming: LEFT,
            pos: (x + 1, y),
        },
    ]
}

fn prefill_map(map: &mut [Vec<u8>]) {
    loop {
        let mut changed = false;
        for y in 1..(map.len() - 1) {
            for x in 1..(map[0].len() - 1) {
                if map[y][x] != UNKNOWN {
                    continue;
                }

                if let Some(wire) = Connections::at(map, x, y).forced() {
                    map[y][x] = wire;
                    changed = true;
                }
            }
        }

        if !changed {
            return;
        }
    }
}

enum Component {
    Open,
    Closed(usize),
}

fn trace_component(grid: &[Vec<u8>], x: usize, y:usize) -> Component {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::from([(x, y)]);

    while let Some((x, y)) = queue.pop_front() {
        let topo = grid[y][x];
        if topo == UNKNOWN {
            return Component::Open;
        }
        if topo == OBSTACLE || !visited.insert((y, x)) {
            continue;
        }

        for Topo{outgoing, incoming: _, pos} in get_neighbors(x,y) {
            if topo & outgoing != 0 {
                queue.push_back(pos);
            }
        }
    }
    Component::Closed(visited.len())
}

fn fill_map(map: &mut Map, pending: &[(usize, usize)], cell_count: usize) -> bool {
    let Some((&(x, y), remaining)) = pending.split_first() else {
        for (y, row) in map.data.iter().enumerate() {
            if let Some(x) = row.iter().position(|&tile| tile != OBSTACLE) {
                return match trace_component(&map.data, x, y) {
                    Component::Closed(n) => n == cell_count,
                    Component::Open => false,
                };
            }
        }
        return cell_count == 0;
    };

    let connections = Connections::at(&map.data, x, y);
    for w in WIRES.iter().filter(|w| w.topo.count_ones() == 2) {
        if !connections.allowed(w.topo) {
            continue;
        }

        map.data[y][x] = w.topo;
        let possible_candidate = match trace_component(&map.data, x, y) {
            Component::Open => true,
            Component::Closed(n) => n == cell_count,
        };
        if possible_candidate && fill_map(map, remaining, cell_count) {
            return true;
        }

        map.data[y][x] = UNKNOWN;
    }
    false
}

fn solve(input: &str, full: bool) -> (usize, Vec<Vec<u8>>) {
    let mut map = Map::new(input);

    prefill_map(&mut map.data);
    if full {
        let mut trace_count = 0;
        let mut pending = Vec::new();
        for (y, row) in map.data.iter().enumerate() {
            for (x, &tile) in row.iter().enumerate() {
                if tile != OBSTACLE {
                    trace_count += 1;
                }
                if tile == UNKNOWN {
                    pending.push((x, y));
                }
            }
        }
        assert!(fill_map(&mut map, &pending, trace_count));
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

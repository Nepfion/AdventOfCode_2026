use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs,
    path::Path,
};

#[derive(Clone, PartialEq, Copy, Eq, Hash, PartialOrd, Ord)]
enum Entry {
    Left,
    Right,
    Top,
    Bottom,
}

impl Entry {
    fn from(size: usize, x: usize, y: usize) -> Option<Entry> {
        let mid = size / 2;
        let last = size - 1;
        match (x, y) {
            (0, y) if y == mid => Some(Entry::Left),
            (x, y) if x == last && y == mid => Some(Entry::Right),
            (x, y) if x == mid && y == last => Some(Entry::Bottom),
            (x, 0) if x == mid => Some(Entry::Top),
            _ => None,
        }
    }
}

struct Room {
    recursive: Vec<Vec<char>>,
    cost: HashMap<(Entry, Entry), usize>,
}

impl Room {
    fn get_cost(&self, from: Entry, to: Entry) -> Option<usize> {
        self.cost.get(&(from, to)).copied()
    }
}

type Point = (usize, usize);

fn calc_room_cost(layout: &[Vec<char>]) -> HashMap<(Entry, Entry), usize> {
    let mut result = HashMap::new();

    let size = layout.len();
    let endpoints = [
        (0, size / 2),
        (size - 1, size / 2),
        (size / 2, size - 1),
        (size / 2, 0),
    ];

    for (x, y) in endpoints {
        let start_entry = Entry::from(size, x, y).unwrap();
        let mut queue = VecDeque::from([((x as isize, y as isize), 0)]);
        let mut visited = HashSet::new();

        while let Some(((x, y), cost)) = queue.pop_front() {
            if !visited.insert((x, y)) {
                continue;
            }
            if let Some(entry) = Entry::from(size, x as usize, y as usize) {
                result.insert((start_entry, entry), cost);
            }

            for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1isize), (0, 1)] {
                let (new_x, new_y) = (x + dx, y + dy);
                if let Some(&'.') = layout
                    .get(new_y as usize)
                    .and_then(|r| r.get(new_x as usize))
                {
                    queue.push_back(((new_x, new_y), cost + 1));
                }
            }
        }
    }

    result
}

fn parse_map(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();
    let mut iter = input.lines();
    while let Some(line) = iter.next() {
        let mut parts = line.split('"');
        let name = match (parts.next(), parts.next(), parts.next()) {
            (Some("Room "), Some(name), Some(":")) => name.chars().next().unwrap(),
            _ => continue,
        };

        iter.next(); // skip empty line
        let mut rec_layout = Vec::new();
        while let Some(rec_line) = iter.next()
            && !rec_line.is_empty()
        {
            rec_layout.push(rec_line.chars().collect::<Vec<char>>());
        }

        let mut mun_layout = Vec::new();
        while let Some(mun_line) = iter.next()
            && !mun_line.is_empty()
        {
            mun_layout.push(mun_line.chars().collect::<Vec<char>>());
        }

        let cost = calc_room_cost(&mun_layout);
        rooms.insert(
            name,
            Room {
                recursive: rec_layout,
                cost,
            },
        );
    }

    rooms
}

fn main() {
    let filename = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let input = fs::read_to_string(&filename).expect("Failed to parse map.");
    let rooms = parse_map(&input);
    println!("Part 1: {}", solve_part1(&rooms, 8));
}

fn solve_part1(rooms: &HashMap<char, Room>, rec_expansions: usize) -> usize {
    let start_room_name = 'T';
    let start_room = &rooms[&start_room_name];
    let width = start_room.recursive[0].len();
    let height = start_room.recursive.len();

    // All possible paths for room 'char' from it's entries to vec of exits and their costs
    // for each level;
    // For example: costs[0][('T', (0, 2))] = [(6, (4, 2)), (6 (2, 0)), (4, (2, 4))]
    // T:
    // 92tt9
    // 2929t
    // TTt2T
    // ttt29
    // 99t9t

    // ##.##
    // ##..#
    // ..#..
    // #...#
    // ##.##
    //
    // Level 1:
    // ##.####.####.####.####.##
    // ###.##..####..###..####.#
    // ..#....#....#....#....#..
    // #.#####..##..###..###.###
    // ##.####.####.####.####.##
    // ##.####.####.####.####.##
    // #..#####.##..#####.###..#
    // ..#....#....#....#....#..
    // ##..##.#####..##.####..##
    // ##.####.####.####.####.##
    // ##.####.####.####.####.##
    // ##..###..###..##..####..#
    // ..#....#....#....#....#..
    // #...##...##..####..##...#
    // ##.####.####.####.####.##
    // ##.####.####.####.####.##
    // ##..###..###..##..#####.#
    // ..#....#....#....#....#..
    // #..###..###..####..##.###
    // ##.####.####.####.####.##
    // ##.####.####.####.####.##
    // ###.####.###..####.###..#
    // ..#....#....#....#....#..
    // #.####.####..###.####..##
    // ##.####.####.####.####.##
    //
    // Level 0 is mundane layout
    let mut costs =
        vec![HashMap::<(char, Point), Vec::<(usize, Point)>>::new(); rec_expansions + 2];
    let endpoints = [
        (0, height / 2),
        (width - 1, height / 2),
        (width / 2, 0),
        (width / 2, height - 1),
    ];
    // Init level 0 from mundane layout:
    // iterate over each room and it's each entry, if path exists from this entry to exit, then add
    // to costs
    for (room_name, room) in rooms {
        for (x, y) in endpoints {
            for (i, dir) in [Entry::Left, Entry::Right, Entry::Top, Entry::Bottom]
                .iter()
                .enumerate()
            {
                if (x, y) == endpoints[i] {
                    continue;
                }

                if let Some(cost) = room.get_cost(Entry::from(width, x, y).unwrap(), *dir) {
                    costs[0]
                        .entry((*room_name, (x, y)))
                        .or_default()
                        .push((cost, endpoints[i]));
                }
            }
        }
    }

    let mut room_size = width;
    for level in 1..=rec_expansions + 1 {
        // we need only previous level and current
        let (prev, next) = costs.split_at_mut(level);
        let prev = &prev[level - 1];
        let next = &mut next[0];

        for (&room_name, room) in rooms {
            // on the last rec expansion we need only start room, so avoid unnesaccary computation
            if level == rec_expansions + 1 && room_name != start_room_name {
                continue;
            }

            // we need to prepare list of candidates: points that describe perimeter of the room,
            // on level 0 our candidates were only known endpoints.
            // for each candidate we will build a list of it's paths to other candidates.
            // For level 0, candidates.len() == 4, for level 1 - 20, level 2 - 100, etc...
            // Each candidate: (x, y, (prev_x, prev_y))
            let mut candidates = vec![];
            for y in 0..height {
                for x in 0..width {
                    if x != 0 && x != width - 1 && y != 0 && y != height - 1 {
                        continue;
                    }

                    let cur_room_name = room.recursive[y][x];
                    // iterate over entry points of previous level: for level 1, prev count is 4,
                    // since each mundane room has 4 entries
                    for &(name, (px, py)) in prev.keys() {
                        if name != cur_room_name {
                            continue;
                        }
                        
                        // We need to find those exits that lead us to adjacent rooms on current
                        // level. Some of entries lead us to inner rooms of previous level, we
                        // don't need them.
                        if (x == 0 && px == 0)
                            || (x == width - 1 && px == room_size - 1)
                            || (y == 0 && py == 0)
                            || (y == height - 1 && py == room_size - 1)
                        {
                            candidates.push((x, y, (px, py)));
                        }
                    }
                }
            }

            // sx, sy - coordinates of room in current level,
            // start - coordinates of point in prev level
            for (sx, sy, start) in candidates {
                let mut pq = BinaryHeap::new();
                // visited stores visited room on current level and the point from which we enter
                // this room
                let mut visited: HashSet<(usize, usize, Point)> = HashSet::new();

                let mut exits = HashMap::<Point, usize>::new();

                // convert to global coordinates of current level
                let start_point = (sx * room_size + start.0, sy * room_size + start.1);
                pq.push(Reverse((0usize, (sx, sy, start))));

                while let Some(Reverse((cost, (x, y, entry)))) = pq.pop() {
                    if !visited.insert((x, y, entry)) {
                        continue;
                    }
                    let cur_room_name = room.recursive[y][x];
                    // find paths for outer entry of previous level to adjacent rooms of previous level
                    let Some(paths) = prev.get(&(cur_room_name, entry)) else {
                        continue;
                    };

                    for &(dir_cost, (px, py)) in paths {
                        let new_cost = cost + dir_cost;

                        // (px, py) describe where we are now
                        let (dx, dy, new_entry) = if px == 0 {
                            (-1isize, 0isize, (room_size - 1, py)) // left
                        } else if px == room_size - 1 {
                            (1, 0, (0, py)) // right
                        } else if py == 0 {
                            (0, -1, (px, room_size - 1)) // up
                        } else if py == room_size - 1 {
                            (0, 1, (px, 0)) // bottom
                        } else {
                            unreachable!();
                        };

                        // derive coordinates for current level, suppose that on level 0 we could
                        // made from Left to Right, that means that on level 1 we did dx = 1, dy =
                        // 0 and new_entry (local coords of prev level) now equals (0, height / 2 == py)
                        let new_x = x as isize + dx;
                        let new_y = y as isize + dy;
                        // if we out of bounds that means we found an exit to adjacent rooms of the
                        // next level, so here we fill exits
                        if new_x < 0
                            || new_y < 0
                            || new_x >= width as isize
                            || new_y >= height as isize
                        {
                            let endpoint = (x * room_size + px, y * room_size + py);

                            if endpoint != start_point {
                                exits
                                    .entry(endpoint)
                                    .and_modify(|v| *v = (*v).min(new_cost))
                                    .or_insert(new_cost);
                            }
                            continue;
                        }
                        // otherwise, we are walking around current level:
                        let new_x = new_x as usize;
                        let new_y = new_y as usize;
                        // check for dead end: if the next room on previous level doesn't have a
                        // key for coordinate new_entry, that means that it has no possible paths.
                        let next_room_name = room.recursive[new_y][new_x];
                        if !prev.contains_key(&(next_room_name, new_entry)) {
                            continue;
                        }

                        pq.push(Reverse((new_cost + 1, (new_x, new_y, new_entry))));
                    }
                }
                if !exits.is_empty() {
                    next.insert(
                        (room_name, start_point),
                        exits
                            .into_iter()
                            .map(|(point, cost)| (cost, point))
                            .collect(),
                    );
                }
            }
        }
        room_size *= width;
    }

    let mut answer = usize::MAX;
    for (&(room_name, (x, _)), paths) in &costs[rec_expansions + 1] {
        // looking for most left side of 'T', essentially we iterating over every possible most
        // left point of global map
        if room_name != start_room_name || x != 0 {
            continue;
        }

        for &(cost, (ex, _)) in paths {
            // we need only most right side, which is equals room_size - 1 at this point
            if ex == room_size - 1 {
                answer = answer.min(cost);
            }
        }
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_example() {
        let input = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

        let rooms = parse_map(input);
        assert_eq!(rooms[&'T'].get_cost(Entry::Left, Entry::Right).unwrap(), 6);
        assert_eq!(rooms[&'T'].get_cost(Entry::Left, Entry::Bottom).unwrap(), 4);
        assert_eq!(rooms[&'T'].get_cost(Entry::Left, Entry::Top).unwrap(), 8);
        assert_eq!(rooms[&'T'].get_cost(Entry::Left, Entry::Left).unwrap(), 0);
        assert_eq!(solve_part1(&rooms, 0), 40);
        assert_eq!(solve_part1(&rooms, 1), 222);
        assert_eq!(solve_part1(&rooms, 8), 19472200);
    }
}

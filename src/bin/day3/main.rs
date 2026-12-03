use std::{fs, path::Path};

fn main() {
    let filename = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let map = fs::read_to_string(&filename).expect("Failed to parse map.");

    let result = solve(&map, true);

    println!("{result}");
}

fn solve(map: &str, rotated: bool) -> usize {
    let cols = map.lines().next().expect("Failed to parse map.").len();
    let rows = map.lines().count();
    let bytes: Vec<u8> = map.lines().flat_map(str::bytes).collect();

    let mut result = 0;
    for c in 0..cols {
        for r in 0..rows {
            result += check_quad(&bytes, c, r, cols, rows, rotated);
        }
    }

    result
}

fn check_quad(map: &[u8], c: usize, r: usize, cols: usize, rows: usize, rotated: bool) -> usize {
    let top_left = cols * r + c;
    if !rotated {
        if map[top_left] != b'#' {
            return 0;
        }

        let mut result = 0;
        for width in 1..(cols - c).min(rows - r) {
            let right = top_left + width;
            let bot_left = cols * (r + width) + c;
            let botright = bot_left + width;

            if map[right] == b'#' && map[bot_left] == b'#' && map[botright] == b'#' {
                result += 1;
            }
        }

        result
    } else {
        if map[top_left] != b'#' {
            return 0;
        }

        let mut result = 0;
        for dy in 0..=c.min(rows - r - 1) {
            for w in 1..(cols - c).min(rows - r - dy) {
                let right = top_left + dy * cols + w;
                let bot = top_left + w * cols - dy;
                let bot_right = right + w * cols - dy;

                if map[right] == b'#' && map[bot] == b'#' && map[bot_right] == b'#' {
                    result += 1;
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_examples() {
        let ex1 = "#...#
.....
.....
.....
#...#";
        assert_eq!(1, solve(ex1, false));

        let ex2 = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(1, solve(ex2, false));

        let ex3 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(2, solve(ex3, false));

        let ex4 = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(5, solve(ex4, false));

        let ex5 = "#####
#####
#####
#####
#####";
        assert_eq!(30, solve(ex5, false));
    }

    #[test]
    fn aoc_examples_rot() {
        let examples = [
            "#...#
.....
.....
.....
#...#",
            ".#...
....#
.....
#....
...#.",
            "....#..
.......
#......
.......
......#
.......
..#....",
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            "#######
#######
#######
#######
#######
#######
#######",
        ];

        let expected = [1, 1, 1, 6, 196];
        for e in 0..examples.len() {
            assert_eq!(expected[e], solve(examples[e], true));
        }
    }
}

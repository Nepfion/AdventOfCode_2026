use std::{collections::HashSet, error::Error, fs, path::Path};

fn main() {
    let filename = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let input = fs::read_to_string(&filename).expect("Failed to parse map.");
    println!("part1 {}", solve(&input, 2026).unwrap());
    println!("part2 {}", solve_part2(&input, 2026).unwrap());
}

fn solve(inp: &str, item: i64) -> Result<i64, Box<dyn Error>> {
    let mut acc = item;

    for l in inp.lines() {
        let mut iter = l.split_ascii_whitespace().skip(2);
        let buffer: [Option<&str>; 7] = std::array::from_fn(|_| iter.next());

        match buffer {
            [Some("acc"), Some("+"), Some(number), None, None, None, None] => {
                acc += number.parse::<i64>()?
            }
            [Some(number), Some("-"), Some("acc"), None, None, None, None] => {
                acc = number.parse::<i64>()? - acc
            }
            [
                Some("acc"),
                Some("+"),
                Some(number),
                Some("if"),
                Some("acc"),
                Some("<"),
                Some(cond),
            ] => {
                if acc < cond.parse::<i64>()? {
                    acc += number.parse::<i64>()?
                }
            }
            [
                Some(number),
                Some("-"),
                Some("acc"),
                Some("if"),
                Some("acc"),
                Some("<"),
                Some(cond),
            ] => {
                if acc < cond.parse::<i64>()? {
                    acc = number.parse::<i64>()? - acc
                }
            }
            [
                Some("acc"),
                Some("+"),
                Some(number),
                Some("if"),
                Some("acc"),
                Some(">"),
                Some(cond),
            ] => {
                if acc > cond.parse::<i64>()? {
                    acc += number.parse::<i64>()?
                }
            }
            [
                Some(number),
                Some("-"),
                Some("acc"),
                Some("if"),
                Some("acc"),
                Some(">"),
                Some(cond),
            ] => {
                if acc > cond.parse::<i64>()? {
                    acc = number.parse::<i64>()? - acc
                }
            }
            _ => panic!("unknown statement"),
        };
    }
    Ok(acc)
}

enum Token {
    Var,
    Plus,
    Minus,
    If,
    Less,
    Greater,
    Number(i64),
}

fn solve_part2(inp: &str, item: i64) -> Result<usize, Box<dyn Error>> {
    let strings: Vec<[Option<Token>; 7]> = inp
        .lines()
        .rev()
        .map(|l| {
            let mut tokens = l.split_ascii_whitespace().skip(2);
            std::array::from_fn(|_| match tokens.next() {
                Some("acc") => Some(Token::Var),
                Some("+") => Some(Token::Plus),
                Some("-") => Some(Token::Minus),
                Some("if") => Some(Token::If),
                Some("<") => Some(Token::Less),
                Some(">") => Some(Token::Greater),
                Some(n) => Some(Token::Number(n.parse::<i64>().unwrap())),
                None => None,
            })
        })
        .collect();

    type Interval = (i64, i64);

    fn intersect((s, e): Interval, (min, max): Interval) -> Option<Interval> {
        let res_s = s.max(min);
        let res_e = e.min(max);
        (res_s <= res_e).then_some((res_s, res_e))
    }

    let global_min = i64::MIN;
    let global_max = i64::MAX;
    let mut intervals = vec![(item, item)];
    let mut next = Vec::new();

    for [lhs, op, rhs, if_, var, cmp, limit] in &strings {
        let (reflect, n) = match (lhs, op, rhs) {
            (Some(Token::Var), Some(Token::Plus), Some(Token::Number(n))) => {(false, *n)},
            (Some(Token::Number(n)), Some(Token::Minus), Some(Token::Var)) => {(true, *n)},
            _ => return Err("unknown expr".into()),
        };

        let (take_domain, skip_domain) = match (if_, var, cmp, limit) {
            (None, None, None, None) => ((global_min, global_max), None),
            (Some(Token::If), Some(Token::Var), Some(Token::Less), Some(Token::Number(n))) => {
                ((global_min, *n - 1), Some((*n, global_max)))
            }
            (Some(Token::If), Some(Token::Var), Some(Token::Greater), Some(Token::Number(n))) => {
                ((*n + 1, global_max), Some((global_min, *n)))
            }
            _ => return Err("unknown statement".into()),
        };

        next.clear();
        for &(lo, hi) in &intervals {
            let prev = if reflect {
                (n - hi, n - lo)
            } else {
                (lo - n, hi - n)
            };

            if let Some(range) = intersect(prev, take_domain) {
                next.push(range);
            }
            if let Some(skip_domain) = skip_domain && let Some(range) = intersect((lo, hi), skip_domain) {
                next.push(range);
            }
        }

        next.sort_unstable();
        intervals.clear();
        for &(lo, hi) in &next {
            if let Some(last) = intervals.last_mut()
                && lo <= last.1 + 1 {
                    last.1 = last.1.max(hi);
                    continue;
                }
            intervals.push((lo, hi));
        }
    }

    Ok(usize::try_from(intervals.iter().map(|&(lo, hi)| hi - lo + 1).sum::<i64>())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_example_part1() {
        let ex = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        assert_eq!(solve(ex, 2026).unwrap(), 3545);

        let ex1 = "acc = 4769 - acc if acc < 2385
acc = acc + -359";

        println!("{}", solve_part2(ex1, 2026).unwrap());
    }

    #[test]
    fn aoc_example_part2() {
        let ex = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        assert_eq!(solve_part2(ex, 2026).unwrap(), 40);
    }
}

use std::collections::HashSet;

fn to_oct(mut num: usize) -> usize {
    let mut res = 0;
    let mut shift = 1;

    while num > 0 {
        res += (num % 8) * shift;
        num /= 8;
        shift *= 10;
    }

    res
}

fn mul(num: usize, multiplier: usize) -> usize {
    num * multiplier
}

fn bksp(num: usize) -> usize {
    num / 10
}

fn replace(mut num: usize, src: usize, dst: usize) -> usize {
    if num == 0 && src == 0 {
        return dst;
    }

    let mut res = 0_usize;
    let mut shift = 1;

    while num > 0 {
        let rightmost = num % 10;
        res += shift * (if rightmost == src { dst } else { rightmost });
        num /= 10;
        shift *= 10;
    }

    res
}

fn append(num: usize, digit: usize) -> usize {
    num * 10 + digit
}

fn div(num: usize, div: usize) -> usize {
    num / div
}

fn main() {
    let ops: [Box<dyn Fn(usize) -> usize>; 9] = [
        Box::new(to_oct),
        Box::new(|n| mul(n, 5)),
        Box::new(|n| mul(n, 7)),
        Box::new(bksp),
        Box::new(|n| replace(n, 1, 9)),
        Box::new(|n| replace(n, 0, 7)),
        Box::new(|n| append(n, 6)),
        Box::new(|n| append(n, 1)),
        Box::new(|n| div(n, 3)),
    ];

    println!("Part 1: {}", solve_part1(&ops));
    println!("Part 2: {}", solve_part2(&ops));
}

fn solve_part1(ops: &[Box<dyn Fn(usize) -> usize>]) -> usize {
    let mut unique = HashSet::new();

    fn rec(
        num: usize,
        ops: &[Box<dyn Fn(usize) -> usize>],
        unique: &mut HashSet<(usize, usize)>,
        depth: usize,
    ) {
        if depth > 3 || !unique.insert((num, depth)) {
            return;
        }

        for op in ops.iter() {
            let val = op(num);
            if val == 0 {
                continue;
            }
            rec(val, ops, unique, depth + 1);
        }
    }

    rec(0, ops, &mut unique, 0);
    unique
        .into_iter()
        .map(|(num, _)| num)
        .collect::<HashSet<_>>()
        .iter()
        .sum()
}

fn solve_part2(ops: &[Box<dyn Fn(usize) -> usize>]) -> usize {
    let mut unique = HashSet::new();

    fn rec(num: usize, ops: &[Box<dyn Fn(usize) -> usize>], unique: &mut HashSet<usize>) {
        if num >= 10000 || !unique.insert(num) {
            return;
        }

        for op in ops.iter() {
            let val = op(num);
            if val == 0 {
                continue;
            }
            rec(val, ops, unique);
        }
    }

    rec(0, ops, &mut unique);

    unique.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_example() {
        assert_eq!(89, replace(81, 1, 9));
        assert_eq!(7, replace(0, 0, 7));

        let ops: [Box<dyn Fn(usize) -> usize>; 6] = [
            Box::new(|n| append(n, 9)),
            Box::new(|n| mul(n, 9)),
            Box::new(|n| div(n, 2)),
            Box::new(|n| replace(n, 1, 9)),
            Box::new(to_oct),
            Box::new(bksp),
        ];

        assert_eq!(4268, solve_part1(&ops));
        assert_eq!(35332647, solve_part2(&ops));
    }
}

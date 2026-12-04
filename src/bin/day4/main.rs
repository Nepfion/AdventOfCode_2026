use std::{fs, path::Path};

fn main() {
    let input_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let input = fs::read_to_string(&input_file).expect("failed to read input.txt");

    println!("line separated result is {}", solve(&input, false));
    println!("concat result is {}", solve(&input, true));
}

fn solve(input: &str, flat: bool) -> usize {
    if !flat {
        input.lines().map(optimized_solve).sum()
    } else {
        optimized_solve(&input.lines().collect::<String>())
    }
}

fn optimized_solve(input: &str) -> usize {
    'outer: for cur_len in 1..input.len() {
        let mut mask = vec![b'?'; cur_len];

        for chunk in input.as_bytes().chunks(cur_len) {
            for (c, m) in chunk.iter().zip(mask.iter_mut()) {
                if *m == *c || *c == b'?' {
                    continue;
                }

                if *m == b'?' {
                    *m = *c;
                    continue;
                }

                continue 'outer;
            }
        }

        return cur_len;
    }

    input.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_examples() {
        let ex1 = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        let each_line_expected = [3, 2, 5, 4, 1, 1];
        for (index, line) in ex1.lines().enumerate() {
            assert_eq!(each_line_expected[index], solve(line, false));
            eprintln!("{}/{} finished", index, each_line_expected.len());
        }

        assert_eq!(16, solve(ex1, false));

        let ex2 = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(16, solve(ex2, true));
    }
}

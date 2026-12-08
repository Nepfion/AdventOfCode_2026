fn main() {
    let seed = "nrjgmfpv";
    let pass_start = 1492;
    let pass_len = 16;

    println!("part 1: {}", solve_part1(seed, pass_start, pass_len));
    println!("part 2: {}", solve_part2(seed, pass_start, pass_len));
}

fn get_step_count(seed: &str, pass_start: usize, pass_len: usize) -> usize {
    let pass_end = pass_start + pass_len;

    let step_count = (-1.0 + ((1 + 8 * (pass_end - seed.len())) as f64).sqrt()) / 2.0;
    step_count.ceil() as usize
}

fn get_start_index_for_step(seed: &str, mut step: usize) -> usize {
    if step == 0 {
        return 0;
    }
    step -= 1;
    (step + 1) * step / 2 + seed.len()
}


fn get_step_for_index(seed: &str, index: usize) -> usize {
    if index < seed.len() {
        return 0;
    }

    let step_count = (-1.0 + ((1 + 8 * (index - seed.len())) as f64).sqrt()) / 2.0;
    step_count as usize + 1
}

fn get_previous_index_of(seed: &str, index: usize) -> usize {
    if index < seed.len() {
        return index
    }

    let step = get_step_for_index(seed, index);
    let step_start = get_start_index_for_step(seed, step);

    let rev_src_index = step - (index - step_start) - 1;
    step - 1 + rev_src_index
}

fn solve_part1(seed: &str, pass_start: usize, pass_len: usize) -> String {
    // pass_start numeration from 1
    solve(seed, pass_start - 1, pass_len)
}

fn solve_part2(seed: &str, pass_start: usize, pass_len: usize) -> String {
    // pass_start numeration from 1
    solve(seed, pass_start + 100000000000000 - 1, pass_len)
}

fn solve(seed: &str, pass_start: usize, pass_len: usize) -> String {
    let mut result: String = String::new();
    for i in pass_start..(pass_start + pass_len) {
        let mut cur_ind = i;
        while cur_ind >= seed.len() {
            cur_ind = get_previous_index_of(seed, cur_ind);
        }
        result.push(seed.chars().nth(cur_ind).unwrap());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_example() {
        let seed = "abcde";
        let pass_start = 60;
        let pass_len = 8;
        assert_eq!("dceacbed", solve_part1(seed, pass_start, pass_len));
    }

    #[test]
    fn part2() {
        let seed = "abcde";
        assert_eq!( get_step_count(seed, 59, 8), 11);
        assert_eq!( get_step_count(seed, 59 + 100000000000000, 8), 14142136);

        assert_eq!(get_start_index_for_step(seed, 0), 0);
        assert_eq!(get_start_index_for_step(seed, 1), seed.len());
        assert_eq!(get_start_index_for_step(seed, 2), seed.len() + 1);
        assert_eq!(get_start_index_for_step(seed, 10), 50);
        assert_eq!(get_start_index_for_step(seed, 11), 60);
        
        assert_eq!(get_step_for_index(seed, 2), 0);
        assert_eq!(get_step_for_index(seed, 5), 1);
        assert_eq!(get_step_for_index(seed, 6), 2);
        assert_eq!(get_step_for_index(seed, 59), 10);
        assert_eq!(get_step_for_index(seed, 60), 11);
        assert_eq!(get_step_for_index(seed, 12), 4);

        assert_eq!(get_previous_index_of(seed, 3), 3);
        assert_eq!(get_previous_index_of(seed, 5), 0);
        assert_eq!(get_previous_index_of(seed, 7), 1);
        assert_eq!(get_previous_index_of(seed, 60), 20);

        assert_eq!(solve_part2(seed, 60, 8), "edebcaac");
    }
}

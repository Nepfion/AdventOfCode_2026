use std::{error::Error, fs, io, path::Path};

fn read_program(filepath: &Path) -> io::Result<String> {
    fs::read_to_string(filepath)
}


fn main() -> Result<(), Box<dyn Error>> {
    let filename = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let program = read_program(&filename)?;
    const WEIGHTS: &str = "roygbv";

    let mut cur_i = 0;
    let mut total_program_dist = 0;
    let mut step_count = 0;
    let mut has_red = false;

    for route in program.chars() {
        let Some(next) = WEIGHTS.find(route) else {
            break;
        };

        let dist = (next + WEIGHTS.len() - cur_i - 1) % WEIGHTS.len() + 1;
        cur_i = next;
        total_program_dist += dist;
        step_count += 1;
        has_red |= route == 'r';
    }

    println!("total dist is {total_program_dist}.");

    let shift = if has_red {
        WEIGHTS.len() - 1
    } else {
        WEIGHTS.len()
    };

    let max_possible_dist = if step_count == 0 {
        0
    } else {
        step_count * WEIGHTS.len() - shift
    };
    println!("max possible dist is {max_possible_dist}.");

    Ok(())
}

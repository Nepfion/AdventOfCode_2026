use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

fn read_ids_from_file(filepath: &Path) -> Result<Vec<i32>, Box<dyn Error>> {
    let str_ids = fs::read_to_string(filepath)?;

    let result = str_ids
        .lines()
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(result)
}

fn k_frequent(k: usize, numbers: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut counts = HashMap::new();
    for &x in numbers {
        *counts.entry(x).or_insert(0) += 1;
    }

    let mut items: Vec<_> = counts.into_iter().collect();
    items.sort_unstable_by_key(|&(_, freq)| std::cmp::Reverse(freq));

    let top_k = items
        .iter()
        .take(k)
        .map(|&(number, _)| number)
        .collect();

    let least_k = items
        .iter()
        .rev()
        .take(k)
        .map(|&(number, _)| number)
        .collect();

    (top_k, least_k)
}

fn main() -> Result<(), Box<dyn Error>> {
    let filename = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");
    let k: usize = 3;

    let ids = read_ids_from_file(&filename)?;
    let (top_k, least_k) = k_frequent(k, &ids);

    let mul_top_k: i32 = top_k.iter().product();
    let mul_least_k: i32 = least_k.iter().product();

    println!("Multiplication of top {k} items is {mul_top_k}.");
    println!("Multiplication of least {k} items is {mul_least_k}.");
    Ok(())
}

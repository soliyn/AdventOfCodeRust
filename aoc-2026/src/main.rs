pub mod day01;

use std::fs;
use std::path::Path;

fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/day01/input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));

    let ids: Vec<i32> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap_or_else(|e| panic!("invalid id {line:?}: {e}")))
        .collect();

    let result = day01::get_most_common_id_produce(ids);
    println!("{result}");
}

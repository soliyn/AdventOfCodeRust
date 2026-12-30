#![allow(dead_code)]

pub mod day01;
pub mod day02;

use std::fs;
use std::path::Path;

fn main() {
    day02();
}

fn day02() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/day02/input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));

    let result = day02::get_distance(input.trim());
    println!("{result}");

    let result = day02::get_rearranged_distance(input.trim());
    println!("{result}");
}

fn day01() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/day01/input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));

    let ids: Vec<u32> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.parse()
                .unwrap_or_else(|e| panic!("invalid id {line:?}: {e}"))
        })
        .collect();

    let (most, least) = day01::get_most_and_least_common_id_product(ids);
    println!("Product of 3 most common ids: {most}");
    println!("Product of 3 least common ids: {least}");
}

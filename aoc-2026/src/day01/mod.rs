use std::collections::HashMap;

pub fn get_most_and_least_common_id_product(ids: Vec<u32>) -> (u64, u64) {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(u32, usize)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    let product_of_most_common = by_count.iter().take(3).map(|&(id, _)| id as u64).product();
    let product_of_least_common = by_count
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id as u64)
        .product();

    (product_of_most_common, product_of_least_common)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_of_three_most_common_ids() {
        // counts: 57 -> 6, 43 -> 5, 76 -> 4, 78 -> 3, 45 -> 2, 55 -> 1
        let ids = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = get_most_and_least_common_id_product(ids);
        assert_eq!(result.0, 186276);
        assert_eq!(result.1, 193050);
    }
}

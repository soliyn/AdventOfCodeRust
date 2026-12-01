use std::collections::HashMap;

pub fn get_most_common_id_produce(ids: Vec<i32>) -> i64 {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(i32, usize)> = counts.into_iter().collect();
    // Most frequent first; ties broken by larger id for deterministic results.
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    by_count.iter().take(3).map(|&(id, _)| id as i64).product()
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
        // 57 * 43 * 76
        assert_eq!(get_most_common_id_produce(ids), 186276);
    }
}

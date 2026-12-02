pub fn get_distance(input: &str) -> usize {
    let waypoints: Vec<char> = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv"
        .chars()
        .collect();

    let len = waypoints.len();

    let mut pos = 0;
    for c in input.chars() {
        // Each search starts just after the current position and wraps around
        // to the beginning; one full cycle is enough to find any character.
        let step = (1..=len)
            .find(|&i| waypoints[(pos + i) % len] == c)
            .expect("character not found in waypoints");
        pos += step;
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_distance_test() {
        assert_eq!(get_distance("obbvb"), 16);
        assert_eq!(get_distance("roygbv"), 11);
        assert_eq!(get_distance("vbgyor"), 30);
        assert_eq!(get_distance("vvvvvv"), 35);
    }
}

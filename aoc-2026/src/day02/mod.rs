use waypoint::Waypoint;
use waypoints::Waypoints;

use crate::day02::program::Program;

pub mod program;
pub mod waypoint;
pub mod waypoints;

pub fn get_distance(input: &str) -> usize {
    let mut waypoints = Waypoints::new();

    input
        .chars()
        .map(Waypoint::from_char)
        .map(Option::unwrap)
        .map(|w| waypoints.travel_to(w))
        .sum()
}

pub fn get_rearranged_distance(input: &str) -> usize {
    let mut waypoints = Waypoints::new();
    let mut program = Program::new(input);

    let mut distance: usize = 0;
    loop {
        let unique_instractions = program.get_unique_instructions();
        if unique_instractions.is_empty() {
            break;
        }
        let max_instruction = waypoints.get_max_distance_instruction(unique_instractions);
        program.use_instruction(max_instruction);
        distance += waypoints.travel_to(max_instruction);
    }

    distance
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

    #[test]
    fn get_rearranged_distance_test() {
        assert_eq!(get_rearranged_distance("rybryb"), 32);
        assert_eq!(get_rearranged_distance("rvvvbg"), 33);
        assert_eq!(get_rearranged_distance("groovyyoyo"), 55);
        assert_eq!(get_rearranged_distance("roygbvroygbvroygbv"), 103);
    }
}

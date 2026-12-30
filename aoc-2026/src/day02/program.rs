use std::collections::{HashMap, hash_map::Entry};

use super::Waypoint;

pub struct Program {
    instructions: HashMap<Waypoint, usize>,
}

impl Program {
    pub fn new(input: &str) -> Self {
        let instructions = input
            .chars()
            .map(Waypoint::from_char)
            .map(Option::unwrap)
            .fold(HashMap::new(), |mut i, w| {
                *i.entry(w).or_default() += 1;
                i
            });
        Program { instructions }
    }

    pub fn get_unique_instructions(&mut self) -> Vec<Waypoint> {
        self.instructions.iter().map(|(&key, _)| key).collect()
    }

    pub fn use_instruction(&mut self, instruction: Waypoint) {
        self.dec_or_remove(instruction);
    }

    fn dec_or_remove(&mut self, instruction: Waypoint) {
        if let Entry::Occupied(mut i) = self.instructions.entry(instruction) {
            if *i.get() <= 1 {
                i.remove();
            } else {
                *i.get_mut() -= 1;
            }
            
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

use crate::day02::{program::Program, waypoint::Waypoint};


    #[test]
    fn new_test() {
        let expected = HashMap::from([(Waypoint::Red, 2), (Waypoint::Yellow, 2), (Waypoint::Blue, 1)]);
        let result = Program::new("rybry").instructions;
        assert_eq!(result, expected);
    }

    #[test]
    fn get_unique_instructions_test() {
        let mut expected = vec![Waypoint::Red, Waypoint::Yellow, Waypoint::Blue];
        let mut result = Program::new("rybry").get_unique_instructions();
        expected.sort_unstable();
        result.sort_unstable();
        assert_eq!(result, expected);
    }
}
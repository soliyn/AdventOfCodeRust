use super::Waypoint;
pub struct Waypoints {
    waypoints: Vec<Waypoint>,
    cur_pos: usize,
}

impl Waypoints {
    pub fn new() -> Self {
        let waypoints: Vec<Waypoint> = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv"
            .chars()
            .filter_map(Waypoint::from_char)
            .collect();
        Self {
            waypoints,
            cur_pos: 0,
        }
    }

    pub fn travel_to(&mut self, waypoint: Waypoint) -> usize {
        let step = self.get_step_to_waypoint(waypoint);
        self.cur_pos += step;
        step
    }

    fn get_step_to_waypoint(&self, waypoint: Waypoint) -> usize {
        let len = self.waypoints.len();
        (1..=len)
            .find(|&i| self.waypoints[(self.cur_pos + i) % len] == waypoint)
            .expect("A waypoint should exist in Vec.")
    }

    pub fn get_max_distance_instruction(&mut self, instructions: Vec<Waypoint>) -> Waypoint {
        let mut max_step = 0;
        let mut max_instruction = instructions[0];
        for w in instructions {
            let step = self.get_step_to_waypoint(w);
            if step > max_step {
                max_step = step;
                max_instruction = w;
            }
        }
        max_instruction
    }
}

impl Default for Waypoints {
    fn default() -> Self {
        Self::new()
    }
}

use std::collections::{HashMap, VecDeque};

use crate::core::entities::{Vehicle, Speed, Direction};
use super::Moves;

#[derive(Clone, Debug)]
pub enum DriveOrder {
    Brake,
    Hold,
    Accelerate,
}

pub struct Planner {
    cache: HashMap<String, VecDeque<DriveOrder>>,
}

impl Planner {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    pub fn compute_path(&mut self,movement: &Moves,veh: &Vehicle, route: VecDeque<DriveOrder>,) -> VecDeque<DriveOrder> {
        if veh.out_of_bounds() || movement.states.is_empty() {
            return route;
        }

        // Generate pattern key from route history
        let mut count = (0, 0, 0);
        for step in &route {
            match step {
                DriveOrder::Accelerate => count.0 += 1,
                DriveOrder::Hold => count.1 += 1,
                DriveOrder::Brake => count.2 += 1,
            }
        }
        let key = format!("{}:{}:{}", count.0, count.1, count.2);

        // Return cached path if already explored
        if let Some(cached_path) = self.cache.get(&key) {
            return cached_path.clone();
        }

        // Determine current and next grid cells
        let x = veh.pos.x / 2;
        let y = veh.pos.y / 2;
        let (mut grid_x, mut grid_y) = (vec![x / 20], vec![y / 20]);

        if x % 20 != 0 {
            grid_x.push((x / 20) + 1);
        }
        if y % 20 != 0 {
            grid_y.push((y / 20) + 1);
        }

        let (mut dx, mut dy) = (0, 0);
        match veh.heading {
            Direction::North => dy -= 1,
            Direction::South => dy += 1,
            Direction::East  => dx += 1,
            Direction::West  => dx -= 1,
        }

        for gx in &grid_x {
            for gy in &grid_y {
                if movement.states[0].is_occupied(*gx as usize, *gy as usize)
                    || movement.states[0].is_occupied((*gx as isize + dx as isize) as usize, (*gy as isize + dy as isize) as usize)
                {
                    return VecDeque::new();
                }
            }
        }

        // Option 1: Try accelerating
        if veh.velocity != Speed::High {
            let mut clone_v = veh.clone();
            let mut clone_m = movement.clone();
            let mut clone_r = route.clone();

            clone_v.boost();
            clone_v.navigate();
            clone_m.drop_state();
            clone_r.push_back(DriveOrder::Accelerate);

            let result = self.compute_path(&clone_m, &clone_v, clone_r);
            if !result.is_empty() {
                self.cache.insert(key, result.clone());
                return result;
            }
        }

        // Option 2: Maintain current speed
        {
            let mut hold_v = veh.clone();
            let mut hold_m = movement.clone();
            let mut hold_r = route.clone();

            hold_v.navigate();
            hold_m.drop_state();
            hold_r.push_back(DriveOrder::Hold);

            let result = self.compute_path(&hold_m, &hold_v, hold_r);
            if !result.is_empty() {
                self.cache.insert(key, result.clone());
                return result;
            }
        }

        // Option 3: Decelerate
        if veh.velocity != Speed::No {
            let mut slow_v = veh.clone();
            let mut slow_m = movement.clone();
            let mut slow_r = route.clone();

            slow_v.decelerate();
            slow_v.navigate();
            slow_m.drop_state();
            slow_r.push_back(DriveOrder::Brake);

            let result = self.compute_path(&slow_m, &slow_v, slow_r);
            if !result.is_empty() {
                self.cache.insert(key, result.clone());
                return result;
            }
        }

        self.cache.insert(key, VecDeque::new());
        VecDeque::new()
    }
}

use std::collections::VecDeque;
use sdl2::render::{Texture, WindowCanvas};

use crate::core::entities::{Vehicle, Speed};
use super::{algorithm::{DriveOrder, Planner}, moves::Moves};

#[derive(Clone, Debug)]
pub struct InstructedVehicle {
    pub vehicle: Vehicle,
    pub instructions: VecDeque<DriveOrder>,
}

impl InstructedVehicle {
    pub fn new(vehicle: Vehicle, instructions: VecDeque<DriveOrder>) -> Self {
        Self { vehicle, instructions }
    }

    // Compute driving plan for a vehicle using the motion planner
    pub fn build_from_plan(vehicle: Vehicle, moves: &mut Moves) -> Self {
        let mut planner = Planner::new();
        let mut plan = planner.compute_path(moves, &vehicle, VecDeque::new());

        // Return early if plan couldn't be computed and we already have states
        if plan.is_empty() && !moves.states.is_empty() {
            return Self::new(vehicle, VecDeque::new());
        }

        let mut ghost = vehicle.clone();
        let mut tick = 0;

        // Simulate the vehicle along the plan, marking occupied tiles
        while !ghost.out_of_bounds() {
            let cx = ghost.pos.x / 2;
            let cy = ghost.pos.y / 2;

            if tick >= moves.states.len() {
                moves.add_state();
            }

            let (mut x_blocks, mut y_blocks) = (vec![cx / 20], vec![cy / 20]);
            if cx % 20 != 0 {
                x_blocks.push(cx / 20 + 1);
            }
            if cy % 20 != 0 {
                y_blocks.push(cy / 20 + 1);
            }

            for x in x_blocks {
                for y in &y_blocks {
                    moves.states[tick].occupy(x as usize, *y as usize);
                }
            }

            if tick >= plan.len() {
                if ghost.velocity != Speed::High {
                    plan.push_back(DriveOrder::Accelerate);
                    ghost.boost();
                } else {
                    plan.push_back(DriveOrder::Hold);
                }
                ghost.navigate();
                tick += 1;
                continue;
            }

            match plan[tick] {
                DriveOrder::Accelerate => ghost.boost(),
                DriveOrder::Brake => ghost.decelerate(),
                DriveOrder::Hold => {}
            }

            ghost.navigate();
            tick += 1;
        }

        Self::new(vehicle, plan)
    }

    pub fn follow_instruction(&mut self, canvas: &mut WindowCanvas, texture: &Texture) {
        if let Some(step) = self.instructions.front() {
            match step {
                DriveOrder::Accelerate => self.vehicle.boost(),
                DriveOrder::Brake => self.vehicle.decelerate(),
                _ => {}
            }
        }

        self.vehicle.navigate();
        self.vehicle.draw(canvas, texture);
        self.instructions.pop_front();
    }

    #[inline]
    pub fn is_done(&self) -> bool {
        self.instructions.is_empty()
    }
}

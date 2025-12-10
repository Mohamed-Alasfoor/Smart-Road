use std::collections::{VecDeque, HashSet};
use sdl2::render::{Texture, WindowCanvas};

use crate::core::entities::Vehicle;
use super::{
    instructed_vehicle::InstructedVehicle,
    moves::Moves,
};

#[derive(Default)]
pub struct Intersection {
    
    pub vehicles: VecDeque<InstructedVehicle>,
    pub waiting_room: Vec<Vehicle>,
    pub moves: Moves,

    pub min_time: u32,
    pub max_time: u32,
    pub min_velocity: u32,
    pub max_velocity: u32,
    pub nbr_passed_vehicles: u32,
    avg_velocity: f32,
    pub close_calls: u32,
      currently_close: HashSet<(u64, u64)>, 
}

impl Intersection {
    pub fn new() -> Self {
        Intersection {
            vehicles: VecDeque::new(),
            waiting_room: vec![],
            moves: Moves::new(),
            min_time: u32::MAX,
            max_time: u32::MIN,
            min_velocity: u32::MAX,
            max_velocity: u32::MIN,
            nbr_passed_vehicles: u32::MIN,
            avg_velocity: 0.0,
            close_calls: 0, 
            currently_close: HashSet::new(),
        }
    }

    pub fn waiting(&mut self) {
        let incoming = std::mem::take(&mut self.waiting_room);
        for vehicle in incoming {
            self.add_vehicle(vehicle);
        }
    }

    pub fn add_vehicle(&mut self, mut vehicle: Vehicle) {
        vehicle.elapsed += 1;
        let inst = InstructedVehicle::build_from_plan(vehicle, &mut self.moves);

        if inst.instructions.is_empty() {
            self.waiting_room.push(inst.vehicle);
        } else {
            self.vehicles.push_back(inst);
        }
    }

    pub fn regulate(&mut self, canvas: &mut WindowCanvas, texture: &Texture) {
        let mut removal_indices = vec![];
        let mut speed_accumulator = 0.0;

        for ix in 0..self.vehicles.len() {
            let speed = self.vehicles[ix].vehicle.current_speed();

            self.max_velocity = self.max_velocity.max(speed);
            self.min_velocity = self.min_velocity.min(speed);

            speed_accumulator += speed as f32;
            self.vehicles[ix].vehicle.elapsed += 1;
            self.vehicles[ix].follow_instruction(canvas, texture);

            if self.vehicles[ix].is_done() {
                self.nbr_passed_vehicles += 1;
                removal_indices.push(ix);

                let elapsed = self.vehicles[ix].vehicle.elapsed;
                self.max_time = self.max_time.max(elapsed);
                self.min_time = self.min_time.min(elapsed);
            }
        }

        if !self.vehicles.is_empty() {
            let avg = speed_accumulator / self.vehicles.len() as f32;
            self.avg_velocity = if self.avg_velocity == 0.0 {
                avg
            } else {
                (avg + self.avg_velocity) / 2.0
            };
        }
            // Safety radius (pixels). 45px works well for 40×40 cars.
    const SAFE_R: i32 = 45;
    const SAFE_R2: i32 = SAFE_R * SAFE_R;

    // Build a list of (id, center_x, center_y)
    let mut centers: Vec<(u64, i32, i32)> = Vec::with_capacity(self.vehicles.len());
    for v in &self.vehicles {
        // center of a 40×40 sprite
        let cx = v.vehicle.pos.x + 20;
        let cy = v.vehicle.pos.y + 20;
        centers.push((v.vehicle.id, cx, cy));
    }

    // Check all unordered pairs
    for i in 0..centers.len() {
        for j in (i+1)..centers.len() {
            let (id1, x1, y1) = centers[i];
            let (id2, x2, y2) = centers[j];
            let pair = if id1 < id2 { (id1, id2) } else { (id2, id1) };

            if Self::dist2((x1,y1), (x2,y2)) < SAFE_R2 {
                // Newly close? count once.
                if !self.currently_close.contains(&pair) {
                    self.currently_close.insert(pair);
                    self.close_calls += 1;
                }
            } else {
                // Not close anymore → clear state so a future re-close counts again
                self.currently_close.remove(&pair);
            }
        }
    }

        removal_indices.reverse();
        for index in removal_indices {
            // Clean up any pairs involving removed IDs
            // (collect remaining ids)
            let remaining: Vec<u64> = self.vehicles.iter().map(|v| v.vehicle.id).collect();
            self.currently_close.retain(|(a,b)| remaining.contains(a) && remaining.contains(b));
            self.vehicles.remove(index);
        }
    }

    pub fn average_velocity(&self) -> f32 {
        self.avg_velocity
    }
    fn dist2(a: (i32,i32), b: (i32,i32)) -> i32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    dx*dx + dy*dy
}

}

use sdl2::render::{Texture, WindowCanvas};

use crate::core::entities::Vehicle;
use crate::core::simulations::Intersection;

/// The main controller managing the full road logic
pub struct RoadEngine {
    pub junction: Intersection,     // Handles vehicle movement logic
    car_counter: u32,               // Total vehicles introduced
    avg_speed: f32,                 // Smoothed average speed
}

impl RoadEngine {
    /// Create a fresh road simulation instance
    pub fn init() -> Self {
        RoadEngine {
            junction: Intersection::new(),
            car_counter: 0,
            avg_speed: 0.0,
        }
    }

    /// add a new vehicle into the simulation
    pub fn add_vehicle(&mut self, mut car: Vehicle) {
        self.car_counter += 1;
        car.id = self.car_counter as u64;
        self.junction.add_vehicle(car);
    }

    /// Update simulation and render current state
    pub fn update_frame(&mut self, canvas: &mut WindowCanvas, texture: &Texture) {
        self.junction.waiting();

        // Smooth average speed update (if non-zero)
        let junction_speed = self.junction.average_velocity();
        if junction_speed != 0.0 {
            self.avg_speed = (junction_speed + self.avg_speed) / 2.0;
        }

        self.junction.regulate(canvas, texture);
        self.junction.moves.drop_state();
    }

    /// Generate the current simulation statistics
    pub fn stats(&self) -> RoadStats {
        let min_speed = if self.junction.min_velocity == u32::MAX {
            0
        } else {
            self.junction.min_velocity * 10
        };

        let min_duration = if self.junction.min_time == u32::MAX {
            0.0
        } else {
            self.junction.min_time as f32 / 10.0
        };

        RoadStats {
            total_spawned: self.car_counter - self.junction.waiting_room.len() as u32,
            total_exited: self.junction.nbr_passed_vehicles,
            peak_speed: self.junction.max_velocity * 10,
            lowest_speed: min_speed,
            mean_speed: self.avg_speed * 10.0,
            longest_time: self.junction.max_time as f32 / 10.0,
            shortest_time: min_duration,
            close_calls:   self.junction.close_calls,
        }
    }
}

/// Represents key performance metrics of the simulation
#[derive(Clone, Debug, Copy)]
pub struct RoadStats {
    pub total_spawned: u32,
    pub total_exited: u32,
    pub peak_speed: u32,
    pub lowest_speed: u32,
    pub mean_speed: f32,
    pub longest_time: f32,
    pub shortest_time: f32,
    pub close_calls: u32, 
}

impl RoadStats {
    /// Generate an empty/default stats struct
    pub fn fresh() -> Self {
        RoadStats {
            total_spawned: 0,
            total_exited: 0,
            peak_speed: 0,
            lowest_speed: 0,
            mean_speed: 0.0,
            longest_time: 0.0,
            shortest_time: 0.0,
            close_calls: 0, 
        }
    }
}

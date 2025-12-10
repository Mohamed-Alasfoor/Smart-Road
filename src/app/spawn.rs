//Helper for creating a new vehicle with random turn and speed

use rand::Rng;

use crate::core::{Direction, RoadEngine, Vehicle};

pub fn spawn_vehicle<R: Rng>(
    road: &mut RoadEngine,
    rng:  &mut R,
    w:    u32,
    h:    u32,
    dir:  Direction,
) {
    road.add_vehicle(Vehicle::spawn(w, h, rng.gen(), dir, rng.gen()));
}

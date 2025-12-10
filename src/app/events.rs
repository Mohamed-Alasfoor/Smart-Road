// SDL2 event handling module: listens for user input to control the simulation.

use rand::Rng;
use sdl2::{event::Event, keyboard::Keycode, EventPump};

use crate::core::{Direction, RoadEngine, RoadStats};
use crate::app::spawn;

// ignore SDL key auto-repeat
//  add a small per-direction cooldown
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

struct SpawnLimiter {
    last_n: Option<Instant>,
    last_s: Option<Instant>,
    last_w: Option<Instant>,
    last_e: Option<Instant>,
    last_r: Option<Instant>,
    cooldown: Duration,
}

impl SpawnLimiter {
    fn new() -> Self {
        Self {
            last_n: None,
            last_s: None,
            last_w: None,
            last_e: None,
            last_r: None,
            cooldown: Duration::from_millis(500), 
        }
    }

    fn allow_dir(&mut self, dir: Direction) -> bool {
        let now = Instant::now();
        let slot = match dir {
            Direction::North => &mut self.last_n,
            Direction::South => &mut self.last_s,
            Direction::West  => &mut self.last_w,
            Direction::East  => &mut self.last_e,
        };
        if let Some(t) = *slot {
            if now.duration_since(t) < self.cooldown {
                return false; 
            }
        }
        *slot = Some(now);
        true
    }

    fn allow_random(&mut self) -> bool {
        let now = Instant::now();
        if let Some(t) = self.last_r {
            if now.duration_since(t) < self.cooldown {
                return false;
            }
        }
        self.last_r = Some(now);
        true
    }
}

// One global limiter guarded by a Mutex Sync, so it works in a static
static SPAWN_LIMITER: OnceLock<Mutex<SpawnLimiter>> = OnceLock::new();
fn limiter() -> &'static Mutex<SpawnLimiter> {
    SPAWN_LIMITER.get_or_init(|| Mutex::new(SpawnLimiter::new()))
}

pub enum EventStatus {
    Continue,
    Break,
}

impl EventStatus {
    pub fn is_break(&self) -> bool {
        matches!(self, EventStatus::Break)
    }
}

/// Handles SDL2 events such as quitting, key presses for spawning vehicles, etc.
pub fn handle_events(
    events:     &mut EventPump,
    road:       &mut RoadEngine,
    show_stats: &mut bool,
    stats:      &mut RoadStats,
) -> EventStatus {
    let mut rng = rand::thread_rng();
    let (w, h)  = (800, 800); // fixed canvas size

    for ev in events.poll_iter() {
        match ev {
            // Quit or Escape key: ends simulation
            Event::Quit { .. }
            | Event::KeyDown {
                keycode: Some(Keycode::Escape),
                ..
            } => {
                if *show_stats {
                    return EventStatus::Break;
                }
                *show_stats = true;
                *stats = road.stats();
            }

            // Spawn North (Up / W) 
            Event::KeyDown { keycode: Some(Keycode::Up), repeat, .. }
            | Event::KeyDown { keycode: Some(Keycode::W), repeat, .. } => {
                // ignore OS key auto-repeat; only act on first press
                if !repeat {
                    if let Ok(mut lim) = limiter().lock() {
                        if lim.allow_dir(Direction::North) {
                            spawn::spawn_vehicle(road, &mut rng, w, h, Direction::North);
                        }
                    }
                }
            }

            // Spawn South (Down / S) 
            Event::KeyDown { keycode: Some(Keycode::Down), repeat, .. }
            | Event::KeyDown { keycode: Some(Keycode::S), repeat, .. } => {
                if !repeat {
                    if let Ok(mut lim) = limiter().lock() {
                        if lim.allow_dir(Direction::South) {
                            spawn::spawn_vehicle(road, &mut rng, w, h, Direction::South);
                        }
                    }
                }
            }

            // Spawn West (Left / A) 
            Event::KeyDown { keycode: Some(Keycode::Left), repeat, .. }
            | Event::KeyDown { keycode: Some(Keycode::A), repeat, .. } => {
                if !repeat {
                    if let Ok(mut lim) = limiter().lock() {
                        if lim.allow_dir(Direction::West) {
                            spawn::spawn_vehicle(road, &mut rng, w, h, Direction::West);
                        }
                    }
                }
            }

            // Spawn East (Right / D) 
            Event::KeyDown { keycode: Some(Keycode::Right), repeat, .. }
            | Event::KeyDown { keycode: Some(Keycode::D), repeat, .. } => {
                if !repeat {
                    if let Ok(mut lim) = limiter().lock() {
                        if lim.allow_dir(Direction::East) {
                            spawn::spawn_vehicle(road, &mut rng, w, h, Direction::East);
                        }
                    }
                }
            }

            // R key spawns a vehicle from a random direction
            Event::KeyDown { keycode: Some(Keycode::R), repeat, .. } => {
                if !repeat {
                    if let Ok(mut lim) = limiter().lock() {
                        if lim.allow_random() {
                            let dir: Direction = rng.gen();
                            spawn::spawn_vehicle(road, &mut rng, w, h, dir);
                        }
                    }
                }
            }

            _ => {} // ignore other events
        }
    }

    EventStatus::Continue
}

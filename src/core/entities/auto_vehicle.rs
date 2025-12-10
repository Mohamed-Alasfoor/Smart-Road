use rand::Rng;
use rand::{distributions::Standard, prelude::Distribution};
use sdl2::rect::Rect;
use sdl2::render::{Texture, WindowCanvas};

//Vehicle Entity 
#[derive(Clone, Debug, Copy)]
pub struct Vehicle {
     pub id: u64,
    pub pos: Position,
    pub intent: Turning,
    pub heading: Direction,
    pub velocity: Speed,
    pub arena: Environment,
    pub corner: Pivot,
    pub elapsed: u32,
}

impl Vehicle {
    pub fn spawn(w: u32, h: u32, intent: Turning, heading: Direction, velocity: Speed) -> Self {
     

        let env = Environment::new(w as i32, h as i32);

        Self {
            id: 0,
            pos: Position::generate(w, h, intent, heading),
            intent,
            heading,
            velocity,
            arena: env,
            corner: Pivot::generate(env, heading, intent),
            elapsed: 0,
        }
    }

    pub fn boost(&mut self) {
        use Speed::*;
        self.velocity = match self.velocity {
            No => Low,
            Low => Normal,
            Normal => High,
            High => High,
        };
    }

    pub fn decelerate(&mut self) {
        use Speed::*;
        self.velocity = match self.velocity {
            High => Normal,
            Normal => Low,
            Low => No,
            No => No,
        };
    }

pub fn navigate(&mut self) {
    // Move the vehicle based on current heading
    match self.heading {
        Direction::North => self.pos.y -= self.velocity as i32,
        Direction::South => self.pos.y += self.velocity as i32,
        Direction::East  => self.pos.x += self.velocity as i32,
        Direction::West  => self.pos.x -= self.velocity as i32,
    }

    // Check if it's time to turn (pivot point reached)
    if self.intent != Turning::Straight && self.reached_pivot() {
        // Snap to pivot position
        self.pos = self.corner.position;

        // Apply new heading based on current direction + turning intent
        self.heading = match (self.intent, self.heading) {
            (Turning::Left, Direction::North) => Direction::West,
            (Turning::Left, Direction::South) => Direction::East,
            (Turning::Left, Direction::East)  => Direction::North,
            (Turning::Left, Direction::West)  => Direction::South,

            (Turning::Right, Direction::North) => Direction::East,
            (Turning::Right, Direction::South) => Direction::West,
            (Turning::Right, Direction::East)  => Direction::South,
            (Turning::Right, Direction::West)  => Direction::North,

            _ => self.heading,
        };

        // Clear the turn intent after applying it
        self.intent = Turning::Straight;
    }
}


    pub fn reached_pivot(&self) -> bool {
        if self.corner.over {
            self.pos.x >= self.corner.position.x && self.pos.y >= self.corner.position.y
        } else {
            self.pos.x <= self.corner.position.x && self.pos.y <= self.corner.position.y
        }
    }

    pub fn out_of_bounds(&self) -> bool {
        self.pos.x > self.arena.width || self.pos.x < -40 || self.pos.y > self.arena.height || self.pos.y < -40
    }

    pub fn draw(&self, canvas: &mut WindowCanvas, texture: &Texture) {
        let dest = Rect::new(self.pos.x, self.pos.y, 40, 40);
        let sprite = match self.heading {
            Direction::South => Rect::new(3, 5, 60, 60),
            Direction::North => Rect::new(3, 205, 60, 60),
            Direction::East  => Rect::new(3, 135, 60, 60),
            Direction::West  => Rect::new(3, 65, 60, 60),
        };

        canvas.copy(texture, sprite, dest).unwrap();
    }

    pub fn current_speed(&self) -> u32 {
        self.velocity as u32
    }
}

// -- Pivot Point --
#[derive(Clone, Debug, Copy)]
pub struct Pivot {
    position: Position,
    over: bool,
}

impl Pivot {
    pub fn generate(env: Environment, dir: Direction, intent: Turning) -> Self {
        // Compute pivot point based on intended turn and direction
        let mut pos = env.center;
        let mut over = true;

        use Direction::*;
        use Turning::*;

        match intent {
            Straight => {},
            Right => match dir {
                North => { pos = Position { x: env.center.x + 80, y: env.center.y + 80 }; over = false; },
                South => { pos = Position { x: env.center.x - 120, y: env.center.y - 120 }; },
                West  => { pos = Position { x: env.center.x + 80, y: env.center.y - 120 }; over = false; },
                East  => { pos = Position { x: env.center.x - 120, y: env.center.y + 80 }; },
            },
            Left => match dir {
                North => { pos = Position { x: env.center.x, y: env.center.y - 40 }; over = false; },
                South => { pos = Position { x: env.center.x - 40, y: env.center.y }; },
                West  => { pos = Position { x: env.center.x - 40, y: env.center.y - 40 }; over = false; },
                East  => { pos = Position { x: env.center.x, y: env.center.y }; },
            },
        }

        Self { position: pos, over }
    }
}

// -- Enumerations --
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Turning {
    Left,
    Right,
    Straight,
}

impl Distribution<Turning> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Turning {
        match rng.gen_range(0..=2) {
            0 => Turning::Left,
            1 => Turning::Right,
            _ => Turning::Straight,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Direction {
    North,
    South,
    West,
    East,
}

impl Distribution<Direction> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Direction {
        match rng.gen_range(0..=3) {
            0 => Direction::North,
            1 => Direction::South,
            2 => Direction::West,
            _ => Direction::East,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Speed {
    No = 0,
    Low = 10,
    Normal = 20,
    High = 30,
}

impl Distribution<Speed> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Speed {
        match rng.gen_range(0..=2) {
            0 => Speed::Low,
            1 => Speed::Normal,
            _ => Speed::High,
        }
    }
}

// -- Coordinates --
#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub fn generate(w: u32, h: u32, intent: Turning, dir: Direction) -> Self {
        let offset = match intent {
            Turning::Left => 0,
            Turning::Right => 80,
            Turning::Straight => 40,
        };

        match dir {
            Direction::North => Self { x: (w / 2 + offset) as i32, y: h as i32 },
            Direction::West  => Self { x: w as i32, y: (h / 2 - 40 - offset) as i32 },
            Direction::South => Self { x: (w / 2 - 40 - offset) as i32, y: -40 },
            Direction::East  => Self { x: -40, y: (w / 2 + offset) as i32 },
        }
    }
}

// -- Simulation Area --
#[derive(Clone, Copy, Debug)]
pub struct Environment {
    pub width: i32,
    pub height: i32,
    pub center: Position,
}

impl Environment {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            center: Position {
                x: width / 2,
                y: height / 2,
            },
        }
    }
}

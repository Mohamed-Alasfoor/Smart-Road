# Smart Road – Autonomous Intersection Simulation

## Overview
Smart Road is a Rust + SDL2 project that simulates a **4-way intersection** managed **without traffic lights**.  
Instead of lights, the system coordinates **autonomous vehicles (AVs)** using a **smart intersection management strategy** that relies on predictive path planning and speed control.  

The simulation shows vehicles entering the intersection, following their routes (left, straight, right), and leaving safely while respecting a configurable **safety distance**. At the end of the simulation, key **traffic statistics** are displayed.

---

## Features
- **Cross intersection** with 3 fixed lanes per direction:
  - Left turn
  - Straight
  - Right turn
- **Autonomous vehicle logic**
  - Each car has an assigned route and fixed lane.
  - Supports **≥3 speed tiers** (`Low`, `Normal`, `High`, plus `No` for stop).
  - Vehicles accelerate, hold, or brake based on planning.
- **Collision avoidance**
  - Predictive planning prevents cars from entering occupied cells.
  - **Safe radius (45px)** ensures near-misses are logged as “close calls”.
- **Path planning algorithm**
  - Recursive planner chooses a safe sequence of `Accelerate`, `Hold`, `Brake`.
  - Uses a **timeline of 20×20 occupancy grids** to book future positions.
- **Animation**
  - Vehicles rotate and follow realistic pivot points when turning.
  - Map and cars rendered using SDL2 textures.
- **Keyboard commands**
  - `↑ / W` – spawn vehicle heading **South → North**
  - `↓ / S` – spawn vehicle heading **North → South**
  - `← / A` – spawn vehicle heading **East → West**
  - `→ / D` – spawn vehicle heading **West → East**
  - `R` – spawn a vehicle from a **random direction**
  - `Esc` – toggle statistics screen / exit simulation
- **Anti-spam spawn**
  - Per-direction cooldown avoids stacked spawns.
  - Vehicles that cannot be scheduled immediately wait until space frees.
- **Statistics on exit**
  - Total cars spawned and exited
  - Peak, lowest, and mean speeds
  - Longest and shortest crossing times
  - Number of close calls

---

## Project Structure

```
src/
├── app/ # App entry point, SDL2 loop & input
│ ├── events.rs # Keyboard input (spawn, quit, etc.)
│ ├── init.rs # Window & SDL initialization
│ ├── loop_handler.rs# Main loop (render + update)
│ ├── spawn.rs # Vehicle spawning helper
│ └── mod.rs
├── core/ # Core simulation logic
│ ├── entities/ # Vehicle entity and physics
│ │ └── auto_vehicle.rs
│ ├── simulations/ # Smart intersection algorithm
│ │ ├── algorithm.rs # Recursive planner
│ │ ├── instructed_vehicle.rs# Vehicle + instruction plan
│ │ ├── intersection.rs # Intersection manager & stats
│ │ ├── moves.rs # Timeline of occupancy states
│ │ ├── state.rs # 20x20 grid per tick
│ │ └── mod.rs
│ ├── road_engine.rs # Main controller (stats, update loop)
│ └── mod.rs
├── graphics/ # Rendering
│ ├── atlas.rs # Tile atlas (map textures)
│ ├── scene.rs # Draw city map
│ ├── ui.rs # Draw statistics screen
│ └── mod.rs
└── lib.rs # Module exports
```

## Installation & Running
### Prerequisites
- **Rust** (stable)  
- **SDL2** development libraries installed  
- **SDL2_image** and **SDL2_ttf** libraries  

## RUN
- cargo run
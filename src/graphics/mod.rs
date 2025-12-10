//! Graphics subsystem facade.
//
//! Other modules should `use crate::graphics::*;` and everything
//! continues to work exactly like before.

pub mod atlas;
pub mod scene;
pub mod ui;


// re-export “public API” so old call-sites compile unchanged
pub use atlas::{CityAtlas, init_city_atlas};
pub use scene::*;
pub use ui::render_stats;


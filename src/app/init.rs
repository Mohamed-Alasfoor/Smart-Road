// SDL2 window, canvas, tile/atlas setup.
use sdl2::render::WindowCanvas;

use crate::graphics::{dest_tile, init_city_atlas};
use crate::graphics::CityAtlas;

pub struct InitResources {
    pub canvas: WindowCanvas,
    pub tile:   u32,
    pub atlas:  CityAtlas,
}

pub fn initialize() -> InitResources {
    //SDL objects 
    let sdl   = sdl2::init().unwrap();
    let video = sdl.video().unwrap();

    let window = video
        .window("smart-road", 800, 800)
        .position_centered()
        .build()
        .unwrap();

    let canvas = window.into_canvas().build().unwrap();
    let (win_w, _) = canvas.output_size().unwrap();

    //helpers for map drawing 
    let atlas = init_city_atlas();
    let tile  = dest_tile(win_w);

    InitResources { canvas, tile, atlas }
}


//The main game loop

use std::time::Duration;
use sdl2::image::LoadTexture;
use sdl2::pixels::Color;


use crate::app::{events, init};
use crate::core::{RoadEngine, RoadStats};
use crate::graphics::{render_city, render_stats};

pub fn run() {
    // static resources
    let init::InitResources {
        mut canvas,
        tile,
        atlas,
    } = init::initialize();

    //dynamic resources 
    let texture_creator = canvas.texture_creator();
    let car_texture  = texture_creator.load_texture("assets/car.png").unwrap();
    let city_texture = texture_creator.load_texture("assets/street.png").unwrap();

    let ttf_ctx = sdl2::ttf::init().unwrap();
    let font_path = if cfg!(target_os = "windows") {
    "C:\\Windows\\Fonts\\arial.ttf"
       } else if cfg!(target_os = "linux") {
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
       } else if cfg!(target_os = "macos") {
    "/System/Library/Fonts/SFNSDisplay.ttf"
       } else {
    panic!("Unsupported OS: No default font path specified");
       };

let font = ttf_ctx.load_font(font_path, 28).expect("Failed to load system font");


    // game state 
    let sdl          = sdl2::init().unwrap();
    let mut event_pump = sdl.event_pump().unwrap();

    let mut road       = RoadEngine::init();
    let mut show_stats = false;
    let mut stats      = RoadStats::fresh();

    // main loop
    'running: loop {
        if events::handle_events(&mut event_pump, &mut road, &mut show_stats, &mut stats).is_break()
        {
            break 'running;
        }

        canvas.set_draw_color(Color::WHITE);
        canvas.clear();

        if show_stats {
            render_stats(&mut canvas, &font, &stats).unwrap();
        } else {
            render_city(&mut canvas, &city_texture, &atlas, tile);
            road.update_frame(&mut canvas, &car_texture);
        }

        canvas.present();
        std::thread::sleep(Duration::from_millis(100));
    }
}

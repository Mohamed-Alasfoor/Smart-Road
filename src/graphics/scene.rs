use sdl2::{rect::Rect, render::{Texture, WindowCanvas}};

use super::atlas::CityAtlas;

pub fn render_city(
    canvas: &mut WindowCanvas,
    tex:    &Texture,
    _atlas: &CityAtlas,   
    _tile:  u32           
) {
    let (win_w, win_h) = canvas.output_size().unwrap();
    let dst = Rect::new(0, 0, win_w, win_h);
    canvas.copy(tex, None, dst).unwrap();
}

pub fn dest_tile(window_w: u32) -> u32 {
    (window_w - 4) / 18
}
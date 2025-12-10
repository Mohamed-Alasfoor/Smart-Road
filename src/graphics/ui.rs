// Heads-up-display / performance overlay for simulation statistics

use sdl2::{
    pixels::Color,
    rect::Rect,
    render::WindowCanvas,
    ttf::Font,
};

use crate::core::RoadStats;

/// Render a center-screen overlay showing all key simulation metrics
pub fn render_stats(
    canvas: &mut WindowCanvas,
    font: &Font,
    data: &RoadStats,
) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(30, 30, 30));
    canvas.clear();

    let metrics = [
        format!("TOTAL SPAWNED  : {}", data.total_spawned),
        format!("CARS EXITED    : {}", data.total_exited),
        format!("TOP SPEED      : {} KM/H", data.peak_speed),
        format!("LOWEST SPEED   : {} KM/H", data.lowest_speed),
        format!("MEAN SPEED     : {:.1} KM/H", data.mean_speed),
        format!("LONGEST TIME   : {:.1} S", data.longest_time),
        format!("SHORTEST TIME  : {:.1} S", data.shortest_time),
        format!("CLOSE CALLS    : {}", data.close_calls),
    ];

    let spacing = font.height() + 8;
    let (width, height) = canvas.output_size()?;
    let y_origin = ((height - (metrics.len() as u32 * spacing as u32)) / 2) as i32;

    for (i, line) in metrics.iter().enumerate() {
        let surface = font
            .render(line)
            .blended(Color::RGB(255, 255, 255))
            .map_err(|e| e.to_string())?;

        let texture_creator = canvas.texture_creator();
        let texture = texture_creator
            .create_texture_from_surface(&surface)
            .map_err(|e| e.to_string())?;

        let dims = texture.query();
        let dest_rect = Rect::new(
            ((width - dims.width) / 2) as i32,
            y_origin + (i as i32 * spacing as i32),
            dims.width,
            dims.height,
        );

        canvas.copy(&texture, None, Some(dest_rect))?;
    }

    canvas.present();
    Ok(())
}

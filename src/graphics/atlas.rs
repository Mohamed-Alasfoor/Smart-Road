use sdl2::rect::Rect;

/// All 16×16 sprites we need from `street.png`.
#[derive(Clone, Debug)]
pub struct CityAtlas {
    pub corner_tl:   Rect,
    pub corner_tr:   Rect,
    pub corner_bl:   Rect,
    pub corner_br:   Rect,
    pub edge_top:    Rect,
    pub edge_bot:    Rect,
    pub edge_left:   Rect,
    pub edge_right:  Rect,
    pub fill:        Rect,
    pub line_vert:   Rect,
    pub line_horz:   Rect,
    pub center_vert: Rect,
    pub center_horz: Rect,
}

pub fn init_city_atlas() -> CityAtlas {
    CityAtlas {
        corner_tl:   Rect::new(208, 608, 16, 16),
        edge_top:    Rect::new(272, 608, 16, 16),
        corner_tr:   Rect::new(304, 608, 16, 16),
        edge_left:   Rect::new(208, 640, 16, 16),
        fill:        Rect::new(336, 640, 16, 16),
        edge_right:  Rect::new(304, 640, 16, 16),
        corner_bl:   Rect::new(208, 704, 16, 16),
        edge_bot:    Rect::new(272, 704, 16, 16),
        corner_br:   Rect::new(304, 704, 16, 16),
        line_vert:   Rect::new(48, 608, 16, 16),
        line_horz:   Rect::new(64, 608, 16, 16),
        center_vert: Rect::new(22, 640, 6, 15),
        center_horz: Rect::new(54, 640, 6, 15),
    }
}

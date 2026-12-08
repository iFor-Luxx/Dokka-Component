//! La ✕ que borra lo escrito: un círculo gris al final de la casilla.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

use super::view::search_contains_at;

const SIDE: f32 = 16.0;
const INSET: f32 = 8.0;
const CIRCLE: Color = Color::rgba(128, 128, 134, 255);

/// El círculo y su aspa.
#[derive(Debug, Clone)]
pub struct SearchClear {
    pub circle: Panel,
    pub cross: Text,
}

/// Sitio de la ✕ dentro de la casilla `field`.
pub fn search_clear_bounds(field: Rect) -> Rect {
    Rect {
        x: field.x + field.width - INSET - SIDE,
        y: field.y + (field.height - SIDE) / 2.0,
        width: SIDE,
        height: SIDE,
    }
}

/// La ✕, solo cuando hay algo escrito.
pub fn search_clear(field: Rect, query: &str) -> Option<SearchClear> {
    if query.is_empty() {
        return None;
    }
    let bounds = search_clear_bounds(field);
    Some(SearchClear {
        circle: Panel {
            bounds,
            corner_radius: SIDE / 2.0,
            border_width: 0.0,
            tint: CIRCLE,
            border: CIRCLE,
        },
        cross: Text {
            x: bounds.x + SIDE / 2.0,
            center_y: bounds.y + SIDE / 2.0 - 0.5,
            content: "✕".to_owned(),
            size: 9.0,
            is_bold: true,
            color: Color::rgba(255, 255, 255, 255),
            align: TextAlign::Center,
        },
    })
}

/// `true` si el punto cae en la ✕ y hay algo que borrar.
pub fn search_clear_at(field: Rect, query: &str, x: f32, y: f32) -> bool {
    !query.is_empty() && search_contains_at(search_clear_bounds(field), x, y)
}

//! El menú de sugerencias que cuelga de la casilla de una barra de
//! herramientas, y el halo de la casilla enfocada. Medido de la imagen de la
//! guía de Apple ("Search fields").

use dokka_scene::{Color, Panel, Rect};

use super::view::search_contains_at;

pub const SUGGESTION_HEIGHT: f32 = 28.0;
const MENU_RADIUS: f32 = 14.0;
/// Aire entre el borde del menú y sus filas; el radio del resaltado es el del
/// menú menos este aire, para que sean concéntricos.
const MENU_INSET: f32 = 5.0;
const MENU_GAP: f32 = 6.0;
const HALO: f32 = 3.5;
const ACCENT: Color = Color::rgba(0, 122, 255, 255);

/// Anillo de color alrededor de la casilla enfocada.
pub fn search_halo(field: Rect) -> Panel {
    let height = field.height + HALO * 2.0;
    Panel {
        bounds: Rect {
            x: field.x - HALO,
            y: field.y - HALO,
            width: field.width + HALO * 2.0,
            height,
        },
        corner_radius: height / 2.0,
        border_width: HALO,
        tint: Color { alpha: 0, ..ACCENT },
        border: Color {
            alpha: 110,
            ..ACCENT
        },
    }
}

/// Zona del menú de `count` sugerencias bajo la casilla.
pub fn suggestion_menu(field: Rect, count: usize) -> Rect {
    Rect {
        x: field.x,
        y: field.y + field.height + MENU_GAP,
        width: field.width,
        height: count as f32 * SUGGESTION_HEIGHT + MENU_INSET * 2.0,
    }
}

/// Radio de las esquinas del menú.
pub fn suggestion_radius() -> f32 {
    MENU_RADIUS
}

/// La fila `index` del menú; es también el hueco de su resaltado.
pub fn suggestion_row(menu: Rect, index: usize) -> Rect {
    Rect {
        x: menu.x + MENU_INSET,
        y: menu.y + MENU_INSET + index as f32 * SUGGESTION_HEIGHT,
        width: menu.width - MENU_INSET * 2.0,
        height: SUGGESTION_HEIGHT,
    }
}

/// El resaltado azul de la fila elegida.
pub fn suggestion_highlight(menu: Rect, index: usize) -> Panel {
    Panel {
        bounds: suggestion_row(menu, index),
        corner_radius: MENU_RADIUS - MENU_INSET,
        border_width: 0.0,
        tint: ACCENT,
        border: ACCENT,
    }
}

/// Sugerencia bajo el punto.
pub fn suggestion_at(menu: Rect, count: usize, x: f32, y: f32) -> Option<usize> {
    (0..count).find(|&index| search_contains_at(suggestion_row(menu, index), x, y))
}

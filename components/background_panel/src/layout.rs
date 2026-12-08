//! Posiciones del panel, compartidas por el dibujo y el golpe.

use dokka_scene::{Rect, Size};
use dokka_theme::background as measures;

/// Radio de las esquinas del panel.
pub const BACKGROUND_PANEL_RADIUS: f32 = 20.0;

const WIDTH: f32 = 308.0;
/// Del resaltado de una fila al borde del panel, a los lados y abajo. Con
/// él, las esquinas de ambos quedan concéntricas.
pub(crate) const MARGIN: f32 = 8.0;
/// Del resaltado a lo que lleva dentro: igual a los lados que arriba y abajo.
const INSET: f32 = 6.0;
const TOP: f32 = 6.0;
/// Lado del círculo del icono y del botón de salir.
pub(crate) const CIRCLE: f32 = 26.0;
/// Margen de los textos y los iconos a los lados.
pub(crate) const SIDE: f32 = MARGIN + INSET;
pub(crate) const HEADER: f32 = 30.0;
/// Alto del hueco donde va la línea.
pub(crate) const LINE: f32 = MARGIN * 2.0;
pub(crate) const ROW: f32 = CIRCLE + INSET * 2.0;

/// Tamaño del panel para estas apps (como máximo diez filas).
pub fn background_size(count: usize) -> Size {
    let rows = measures::visible_rows(count).max(1);
    Size {
        width: WIDTH,
        height: TOP + HEADER + LINE + rows as f32 * ROW + MARGIN,
    }
}

/// Fila del título.
pub(crate) fn title_row(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x,
        y: bounds.y + TOP,
        width: bounds.width,
        height: HEADER,
    }
}

/// Fila de la app con este índice.
pub(crate) fn row_rect(bounds: Rect, index: usize) -> Rect {
    Rect {
        x: bounds.x,
        y: bounds.y + TOP + HEADER + LINE + index as f32 * ROW,
        width: bounds.width,
        height: ROW,
    }
}

/// La X de una fila, a la derecha.
pub(crate) fn close_rect(row: Rect) -> Rect {
    Rect {
        x: row.x + row.width - SIDE - CIRCLE,
        y: row.y + (row.height - CIRCLE) / 2.0,
        width: CIRCLE,
        height: CIRCLE,
    }
}

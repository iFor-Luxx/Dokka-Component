//! Icono de estado de la barra superior, con su resaltado al pasar o al abrir.

use dokka_scene::{Icon, IconImage, Panel, Rect, Size};
use dokka_theme::{Theme, menubar, menubar_tray as measures};

/// Hueco pulsable de un icono.
pub(crate) fn menubar_item_size() -> Size {
    Size {
        width: measures::CELL,
        height: menubar::HEIGHT,
    }
}

/// Cápsula translúcida centrada en `cell`, de `width` por el alto del resaltado.
/// Sin `active` mide cero, así no hay que reconstruir capas al pasar el cursor.
pub(crate) fn menubar_hover(theme: &Theme, cell: Rect, width: f32, active: bool) -> Panel {
    let height = measures::ICON_SIDE + measures::HOVER_PADDING * 2.0;
    let bounds = if active {
        Rect {
            x: cell.x + (cell.width - width) / 2.0,
            y: cell.y + (cell.height - height) / 2.0,
            width,
            height,
        }
    } else {
        Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }
    };
    Panel {
        bounds,
        corner_radius: bounds.width.min(bounds.height) / 2.0,
        border_width: 0.0,
        tint: theme.menubar.hover,
        border: theme.menubar.hover,
    }
}

/// El resaltado y el icono dentro de su hueco. `active`: el cursor está encima
/// o su panel está abierto.
pub(crate) fn menubar_item(
    theme: &Theme,
    cell: Rect,
    image: Option<IconImage>,
    active: bool,
) -> (Panel, Icon) {
    let side = measures::ICON_SIDE;
    let icon = Icon {
        x: cell.x + (cell.width - side) / 2.0,
        y: cell.y + (cell.height - side) / 2.0,
        side,
        image,
        placeholder: theme.menubar.background,
        placeholder_radius: 0.0,
    };
    let width = side + measures::HOVER_PADDING * 2.0;
    (menubar_hover(theme, cell, width, active), icon)
}

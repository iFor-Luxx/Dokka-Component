//! Código del idioma en la barra superior, en un recuadro como una tecla.

use crate::item::menubar_hover;
use dokka_scene::{Panel, Rect, Size, Text, TextAlign};
use dokka_theme::{Theme, menubar, menubar_tray as measures};

/// Hueco pulsable del idioma.
pub(crate) fn menubar_language_size() -> Size {
    Size {
        width: measures::LANG_WIDTH,
        height: menubar::HEIGHT,
    }
}

/// El resaltado, el recuadro (sobre el resaltado) y el código, como "ES".
pub(crate) fn menubar_language(
    theme: &Theme,
    cell: Rect,
    code: &str,
    active: bool,
) -> ([Panel; 2], Text) {
    let width = measures::ICON_SIDE + measures::HOVER_PADDING * 2.0;
    let key = Panel {
        bounds: Rect {
            x: cell.x + (cell.width - measures::LANG_BOX_WIDTH) / 2.0,
            y: cell.y + (cell.height - measures::LANG_BOX_HEIGHT) / 2.0,
            width: measures::LANG_BOX_WIDTH,
            height: measures::LANG_BOX_HEIGHT,
        },
        corner_radius: measures::LANG_BOX_RADIUS,
        border_width: 0.0,
        tint: theme.menubar.text,
        border: theme.menubar.text,
    };
    let text = Text {
        x: cell.x + cell.width / 2.0,
        center_y: cell.y + cell.height / 2.0,
        content: code.to_owned(),
        size: measures::LANG_TEXT_SIZE,
        is_bold: true,
        color: theme.panel.text,
        align: TextAlign::Center,
    };
    ([menubar_hover(theme, cell, width, active), key], text)
}

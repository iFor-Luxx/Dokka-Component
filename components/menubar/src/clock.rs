//! Hora de la barra superior, con su resaltado.

use crate::item::menubar_hover;
use dokka_scene::{Panel, Rect, Size, Text, TextAlign};
use dokka_theme::{Theme, menubar as measures, menubar_tray, typography};

/// Hueco reservado a la hora.
pub(crate) fn menubar_clock_size() -> Size {
    Size {
        width: measures::CLOCK_SLOT,
        height: measures::HEIGHT,
    }
}

/// El resaltado y la hora (`time`, ya formateada) centrada en su hueco.
pub(crate) fn menubar_clock(theme: &Theme, cell: Rect, time: &str, active: bool) -> (Panel, Text) {
    let width = cell.width + menubar_tray::HOVER_PADDING * 2.0;
    let text = Text {
        x: cell.x + cell.width / 2.0,
        center_y: cell.y + cell.height / 2.0,
        content: time.to_owned(),
        size: typography::MENU_SIZE,
        is_bold: false,
        color: theme.menubar.text,
        align: TextAlign::Center,
    };
    (menubar_hover(theme, cell, width, active), text)
}

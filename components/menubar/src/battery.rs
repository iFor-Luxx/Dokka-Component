//! Batería de la barra superior: el icono solo o con su porcentaje.

use crate::item::menubar_hover;
use dokka_scene::{Icon, IconImage, Panel, Rect, Size, Text, TextAlign};
use dokka_theme::{Theme, menubar, menubar_tray as measures};

/// Hueco pulsable: más ancho cuando muestra el porcentaje.
pub(crate) fn menubar_battery_size(with_percent: bool) -> Size {
    Size {
        width: if with_percent {
            measures::BATTERY_PERCENT_CELL
        } else {
            measures::CELL
        },
        height: menubar::HEIGHT,
    }
}

/// El resaltado, el icono y, si hay `percent`, el texto a su lado.
pub(crate) fn menubar_battery(
    theme: &Theme,
    cell: Rect,
    image: Option<IconImage>,
    percent: Option<u8>,
    active: bool,
) -> (Panel, Icon, Option<Text>) {
    let side = measures::BATTERY_ICON_SIDE;
    // Con porcentaje el icono va a la izquierda y el texto a su lado.
    let left = percent.map_or((cell.width - side) / 2.0, |_| measures::BATTERY_ICON_INSET);
    let icon = Icon {
        x: cell.x + left,
        y: cell.y + (cell.height - side) / 2.0,
        side,
        image,
        placeholder: theme.menubar.background,
        placeholder_radius: 0.0,
    };
    let text = percent.map(|percent| Text {
        x: icon.x + side + measures::BATTERY_PERCENT_GAP,
        center_y: cell.y + cell.height / 2.0,
        content: format!("{percent} %"),
        size: measures::LANG_TEXT_SIZE,
        is_bold: false,
        color: theme.menubar.text,
        align: TextAlign::Left,
    });
    let width = cell.width - measures::BATTERY_HOVER_MARGIN * 2.0;
    (menubar_hover(theme, cell, width, active), icon, text)
}

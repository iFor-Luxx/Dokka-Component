//! Lado izquierdo de la barra superior: el logo del menú y el nombre de la app.

use dokka_scene::{Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, menubar as measures, typography};

/// Zona pulsable del logo en la barra `bar`.
fn mark_bounds(bar: Rect) -> Rect {
    let side = measures::ICON_SIDE + measures::HOVER_PADDING * 2.0;
    Rect {
        x: bar.x + measures::SIDE_PADDING - measures::HOVER_PADDING,
        y: bar.y + (bar.height - side) / 2.0,
        width: side,
        height: side,
    }
}

/// `true` si el punto cae sobre el logo.
pub(crate) fn menubar_menu_hit(bar: Rect, x: f32, y: f32) -> bool {
    let area = mark_bounds(bar);
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// El resaltado, el logo y el nombre de la app (si no está vacío).
pub(crate) fn menubar_menu(
    theme: &Theme,
    bar: Rect,
    mark: Option<IconImage>,
    app_name: &str,
    active: bool,
) -> (Panel, Icon, Option<Text>) {
    let hover = Panel {
        bounds: if active {
            mark_bounds(bar)
        } else {
            Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            }
        },
        corner_radius: measures::HOVER_RADIUS,
        border_width: 0.0,
        tint: theme.menubar.hover,
        border: theme.menubar.hover,
    };
    let icon = Icon {
        x: bar.x + measures::SIDE_PADDING,
        y: bar.y + (bar.height - measures::ICON_SIDE) / 2.0,
        side: measures::ICON_SIDE,
        image: mark,
        placeholder: theme.menubar.background,
        placeholder_radius: 0.0,
    };
    let name = (!app_name.is_empty()).then(|| Text {
        x: icon.x + icon.side + measures::ICON_GAP,
        center_y: bar.y + bar.height / 2.0,
        content: app_name.to_owned(),
        size: typography::MENU_SIZE,
        is_bold: true,
        color: theme.menubar.text,
        align: TextAlign::Left,
    });
    (hover, icon, name)
}

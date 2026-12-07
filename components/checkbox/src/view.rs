use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

fn check_mark(color: Color) -> Drawing {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 9.0,
        color,
    };
    Drawing {
        shapes: vec![
            line((28.0, 54.0), (44.0, 70.0)),
            line((44.0, 70.0), (74.0, 32.0)),
        ],
    }
}

/// La casilla (borde izquierdo en `x`, centrada en `center_y`), la marca si
/// está puesta y el texto.
pub fn checkbox(
    theme: &Theme,
    x: f32,
    center_y: f32,
    label: &str,
    checked: bool,
) -> (Panel, Option<Icon>, Text) {
    let side = measures::CHECK_SIDE;
    let top = center_y - side / 2.0;
    let panel = Panel {
        bounds: Rect {
            x,
            y: top,
            width: side,
            height: side,
        },
        corner_radius: measures::CHECK_RADIUS,
        border_width: 1.0,
        tint: theme.installer.card,
        border: theme.installer.card_border,
    };
    let mark = checked.then(|| Icon {
        x: x + 2.0,
        y: top + 2.0,
        side: side - 4.0,
        image: Some(IconImage::Drawing(Arc::new(check_mark(
            theme.installer.accent,
        )))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    });
    let text = Text {
        x: x + side + measures::CHECK_GAP,
        center_y,
        content: label.to_owned(),
        size: measures::CHECK_TEXT_SIZE,
        is_bold: false,
        color: theme.installer.text,
        align: TextAlign::Left,
    };
    (panel, mark, text)
}

/// `true` si el punto cae en la casilla o en su texto, de ancho `text_width`
/// (medido por tu renderizador).
pub fn checkbox_hit(x: f32, center_y: f32, text_width: f32, px: f32, py: f32) -> bool {
    let width = measures::CHECK_SIDE + measures::CHECK_GAP + text_width;
    px >= x && px < x + width && (py - center_y).abs() <= measures::CHECK_SIDE / 2.0
}

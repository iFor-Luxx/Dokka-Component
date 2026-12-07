use dokka_scene::{Panel, Rect, Size, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

/// Medida habitual de la etiqueta.
pub fn tag_size() -> Size {
    Size {
        width: measures::TEST_WIDTH,
        height: measures::TEST_PAD_Y * 2.0 + measures::TEST_TEXT_SIZE,
    }
}

/// El fondo y el texto centrado.
pub fn tag(theme: &Theme, bounds: Rect, label: &str) -> (Panel, Text) {
    let panel = Panel {
        bounds,
        corner_radius: measures::TEST_RADIUS,
        border_width: 0.0,
        tint: theme.updates.test_bg,
        border: theme.updates.test_bg,
    };
    let text = Text {
        x: bounds.x + bounds.width / 2.0,
        center_y: bounds.y + bounds.height / 2.0,
        content: label.to_owned(),
        size: measures::TEST_TEXT_SIZE,
        is_bold: true,
        color: theme.updates.test_fg,
        align: TextAlign::Center,
    };
    (panel, text)
}

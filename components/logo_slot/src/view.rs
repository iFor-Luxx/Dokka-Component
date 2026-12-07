use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

/// Lado habitual del hueco.
pub fn logo_slot_side() -> f32 {
    measures::LOGO_SIDE
}

/// El cuadro y su texto, mientras no pongas tu imagen encima.
pub fn logo_slot(theme: &Theme, bounds: Rect, label: &str) -> (Panel, Text) {
    let panel = Panel {
        bounds,
        corner_radius: measures::LOGO_RADIUS.min(bounds.width / 2.0),
        border_width: 1.0,
        tint: theme.installer.card,
        border: theme.installer.card_border,
    };
    let text = Text {
        x: bounds.x + bounds.width / 2.0,
        center_y: bounds.y + bounds.height / 2.0,
        content: label.to_owned(),
        size: measures::LOGO_TEXT_SIZE,
        is_bold: false,
        color: theme.installer.secondary,
        align: TextAlign::Center,
    };
    (panel, text)
}

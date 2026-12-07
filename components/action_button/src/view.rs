use dokka_scene::{Panel, Rect, Size, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

/// Medida del botón.
pub fn action_button_size() -> Size {
    Size {
        width: measures::ABOUT_BUTTON_WIDTH,
        height: measures::ABOUT_BUTTON_HEIGHT,
    }
}

/// `true` si el punto cae dentro del botón.
pub fn action_button_hit(bounds: Rect, x: f32, y: f32) -> bool {
    x >= bounds.x && x < bounds.x + bounds.width && y >= bounds.y && y < bounds.y + bounds.height
}

/// El fondo (con el resaltado si `hovered`) y la etiqueta.
pub fn action_button(
    theme: &Theme,
    bounds: Rect,
    label: &str,
    hovered: bool,
) -> (Vec<Panel>, Text) {
    let mut panels = vec![Panel {
        bounds,
        corner_radius: measures::ABOUT_BUTTON_RADIUS,
        border_width: measures::CARD_BORDER_WIDTH,
        tint: theme.settings.card,
        border: theme.settings.card_border,
    }];
    if hovered {
        panels.push(Panel {
            bounds,
            corner_radius: measures::ABOUT_BUTTON_RADIUS,
            border_width: 0.0,
            tint: theme.settings.hover,
            border: theme.settings.hover,
        });
    }
    let text = Text {
        x: bounds.x + bounds.width / 2.0,
        center_y: bounds.y + bounds.height / 2.0,
        content: label.to_owned(),
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: false,
        color: theme.settings.row_text,
        align: TextAlign::Center,
    };
    (panels, text)
}

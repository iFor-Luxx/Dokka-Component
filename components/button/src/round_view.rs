use std::sync::Arc;

use dokka_scene::{Icon, IconImage, Panel, Rect};
use dokka_theme::{Theme, installer as measures};

use crate::RoundButtonProps;
use crate::round_glyphs::glyph;

/// Lado del botón.
pub fn round_button_side() -> f32 {
    measures::ROUND_SIDE
}

/// El círculo y su dibujo centrado.
pub fn round_button(theme: &Theme, bounds: Rect, props: &RoundButtonProps) -> (Panel, Icon) {
    let tint = if props.pressed {
        theme.installer.card_border
    } else if props.hovered {
        theme.installer.card
    } else {
        theme.installer.close
    };
    let panel = Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 1.0,
        tint,
        border: theme.installer.close_border,
    };
    let side = measures::ROUND_GLYPH_SIDE;
    let icon = Icon {
        x: bounds.x + (bounds.width - side) / 2.0,
        y: bounds.y + (bounds.height - side) / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(glyph(
            props.glyph,
            theme.installer.text,
        )))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    };
    (panel, icon)
}

/// `true` si el punto cae dentro del círculo.
pub fn round_button_hit(bounds: Rect, x: f32, y: f32) -> bool {
    let radius = bounds.height / 2.0;
    let (dx, dy) = (x - bounds.x - radius, y - bounds.y - radius);
    dx * dx + dy * dy <= radius * radius
}

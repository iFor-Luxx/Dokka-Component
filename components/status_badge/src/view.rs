use std::sync::Arc;

use dokka_scene::{Icon, IconImage};
use dokka_theme::{Theme, installer as measures};

use crate::StatusKind;
use crate::glyphs::drawing;

/// Lado habitual de la insignia.
pub fn status_badge_side() -> f32 {
    measures::BADGE_SIDE
}

/// La insignia con su esquina superior izquierda en (`x`, `y`).
pub fn status_badge(theme: &Theme, x: f32, y: f32, side: f32, kind: StatusKind) -> Icon {
    let fill = match kind {
        StatusKind::Success => theme.installer.switch_on,
        StatusKind::Warning => theme.settings.badge[6],
    };
    let scale = measures::BADGE_GLYPH_SIDE / measures::BADGE_SIDE;
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing(
            kind,
            fill,
            theme.menu.highlighted_text,
            scale,
        )))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}

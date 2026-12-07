//! Azulejo de la aplicación: el icono grande de la ventana.

use std::sync::Arc;

use dokka_scene::{Icon, IconImage};
use dokka_theme::{Theme, updates as measures};

/// El azulejo con su esquina superior izquierda en (`x`, `y`).
pub(crate) fn app_mark(theme: &Theme, x: f32, y: f32, side: f32) -> Icon {
    let drawing = dokka_icons::app_mark(theme.updates.app, theme.updates.app_ink);
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder: theme.updates.app,
        placeholder_radius: side * measures::ICON_RADIUS / measures::ICON_SIDE,
    }
}

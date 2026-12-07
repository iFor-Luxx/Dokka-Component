use dokka_scene::{Icon, IconImage, Rect};
use dokka_theme::Theme;

/// Coloca un dibujo centrado en la zona, usando su lado menor.
pub(crate) fn icon(theme: &Theme, bounds: Rect, image: IconImage) -> Icon {
    let side = bounds.width.min(bounds.height);
    Icon {
        x: bounds.x + (bounds.width - side) / 2.0,
        y: bounds.y + (bounds.height - side) / 2.0,
        side,
        image: Some(image),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}

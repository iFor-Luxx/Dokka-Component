//! Ventana minimizada: su miniatura y el sitio del icono pequeño de la app.

use dokka_scene::{Rect, Thumbnail};
use dokka_theme::dock as measures;

/// Miniatura de la ventana `window` en `slot`, y la zona de la insignia donde va
/// el icono de su app. La insignia es proporcional al hueco y asoma un poco.
pub(crate) fn window_thumbnail(window: u64, slot: Rect) -> (Thumbnail, Rect) {
    let side = slot.width * measures::BADGE_SIZE;
    let inside = side * measures::BADGE_INSIDE;
    let badge = Rect {
        x: slot.x + slot.width - inside,
        y: slot.y + slot.height - inside,
        width: side,
        height: side,
    };
    let thumbnail = Thumbnail {
        window,
        bounds: slot,
        reserved_corner: inside,
    };
    (thumbnail, badge)
}

//! Icono de una app en el dock: su imagen, o un cuadro neutro si aún no la tiene.

use dokka_scene::{Icon, IconImage, Rect};
use dokka_theme::{Theme, dock as measures};

/// El icono dentro de su hueco cuadrado. `scale` es el tamaño del dock (1 es el
/// de siempre) y solo afecta a las esquinas del cuadro neutro.
pub(crate) fn dock_icon(theme: &Theme, slot: Rect, image: Option<IconImage>, scale: f32) -> Icon {
    Icon {
        x: slot.x,
        y: slot.y,
        side: slot.width.max(0.01),
        image,
        placeholder: theme.dock.placeholder,
        placeholder_radius: measures::PLACEHOLDER_RADIUS * scale,
    }
}

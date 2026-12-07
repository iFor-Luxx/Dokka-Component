//! Punto que marca en el dock una app abierta, junto al borde de la pantalla.

use dokka_model::DockPosition;
use dokka_scene::{Dot, Rect};
use dokka_theme::{Theme, dock as measures};

/// El punto de un icono (`slot`) dentro de la barra (`bar`), centrado sobre el
/// icono y pegado al lado de la pantalla donde está el dock.
pub(crate) fn running_dot(
    theme: &Theme,
    bar: Rect,
    slot: Rect,
    position: DockPosition,
    scale: f32,
) -> Dot {
    let diameter = measures::DOT_DIAMETER * scale;
    let from_edge = measures::DOT_FROM_BOTTOM * scale;
    let (x, y) = match position {
        DockPosition::Left => (
            bar.x + from_edge - diameter,
            slot.y + (slot.height - diameter) / 2.0,
        ),
        DockPosition::Right => (
            bar.x + bar.width - from_edge,
            slot.y + (slot.height - diameter) / 2.0,
        ),
        DockPosition::Bottom => (
            slot.x + (slot.width - diameter) / 2.0,
            bar.y + bar.height - from_edge,
        ),
    };
    Dot {
        x,
        y,
        diameter,
        color: theme.dock.running_dot,
    }
}

use dokka_glass::presets::SHEET;
use dokka_scene::{Color, GlassPanel, Shadow};

use crate::{SidebarParts, SidebarPlace};

/// Radio de las esquinas de una ventana: lo que sigue la barra lateral pegada a su borde.
pub const WINDOW_RADIUS: f32 = 26.0;

/// El cristal de la barra lateral para el motor. Al borde, sus esquinas de la izquierda siguen la
/// curva de la ventana (`WINDOW_RADIUS`); flotante, todas miden lo mismo. La barra fija no lleva
/// cristal: es la de Settings Window y se pinta con `parts.panel`.
pub fn sidebar_glass(parts: &SidebarParts, place: SidebarPlace, dark: bool) -> GlassPanel {
    let mut panel = parts.panel;
    panel.tint = Color::rgba(0, 0, 0, 0);
    panel.border_width = 1.0;
    panel.border = Color::rgba(0, 0, 0, if dark { 140 } else { 41 });
    GlassPanel {
        panel,
        glass: if dark { SHEET.dark() } else { SHEET },
        shadow: Some(Shadow {
            color: Color::rgba(0, 0, 0, 80),
            blur: 44.0,
            offset: (0.0, 18.0),
        }),
        left_radius: matches!(place, SidebarPlace::Edge).then_some(WINDOW_RADIUS),
    }
}

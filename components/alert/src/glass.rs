use dokka_glass::presets::ALERT;
use dokka_scene::{Color, GlassPanel, Shadow};

use crate::AlertParts;

/// El cristal de la alerta para el motor: desenfoca y aviva lo de detrás, curva la luz en el
/// borde y lleva filo. Su cuerpo es `parts.glass`; el tinte lo pone el cristal, no el panel.
pub fn alert_glass(parts: &AlertParts, dark: bool) -> GlassPanel {
    let mut panel = parts.glass;
    panel.tint = Color::rgba(0, 0, 0, 0);
    panel.border_width = 1.0;
    panel.border = Color::rgba(0, 0, 0, if dark { 140 } else { 41 });
    GlassPanel {
        panel,
        glass: if dark { ALERT.dark() } else { ALERT },
        shadow: Some(Shadow {
            color: Color::rgba(0, 0, 0, 80),
            blur: 44.0,
            offset: (0.0, 18.0),
        }),
        left_radius: None,
    }
}

use dokka_glass::presets::DROP;
use dokka_scene::{DROP_SHADOW, GlassPanel};

use crate::NotificationParts;

/// El cristal de la notificación: el mismo de las gotas y los menús, con su tinte y su borde.
/// Se pone en `scene.glass`, antes de sus iconos y textos.
pub fn notification_glass(parts: &NotificationParts) -> GlassPanel {
    GlassPanel {
        panel: parts.glass,
        glass: DROP,
        shadow: Some(DROP_SHADOW),
        left_radius: None,
    }
}

use dokka_glass::presets::DROP;
use dokka_scene::{Color, GlassPanel, Shadow};

use crate::HelpTag;

/// El cristal de la cajita de ayuda: el mismo de las gotas, con una sombra corta porque es
/// pequeña. Se pone en `scene.glass`, antes de su texto.
pub fn help_tag_glass(tag: &HelpTag) -> GlassPanel {
    GlassPanel {
        panel: tag.panel,
        glass: DROP,
        shadow: Some(Shadow {
            color: Color::rgba(0, 0, 0, 40),
            blur: 12.0,
            offset: (0.0, 4.0),
        }),
        left_radius: None,
    }
}

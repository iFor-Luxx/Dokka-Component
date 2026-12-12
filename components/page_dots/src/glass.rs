use dokka_glass::presets::DOTS;
use dokka_scene::{Color, GlassPanel, Panel, Shadow};

use crate::{PageDotsProps, control_capsule};

/// La cápsula de cristal de los puntos, para el motor: casi sin desenfoque, curva el borde y lleva
/// hilo oscuro y filo de luz.
pub fn dots_glass(props: &PageDotsProps, dark: bool) -> GlassPanel {
    let bounds = control_capsule(props);
    GlassPanel {
        panel: Panel {
            bounds,
            corner_radius: bounds.height / 2.0,
            border_width: 0.0,
            tint: Color::rgba(0, 0, 0, 0),
            border: Color::rgba(0, 0, 0, 0),
        },
        glass: if dark { DOTS.dark() } else { DOTS },
        shadow: Some(Shadow {
            color: Color::rgba(0, 0, 0, 38),
            blur: 20.0,
            offset: (0.0, 6.0),
        }),
        left_radius: None,
    }
}

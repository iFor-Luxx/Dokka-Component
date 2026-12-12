//! La píldora de categoría de la ventana Apps de macOS Tahoe: un rectángulo muy redondeado y
//! translúcido sobre el cristal, con el texto de la categoría. Medida de una captura de Apps
//! (26 de alto, esquinas de 10, texto de 15, 9 de margen a cada lado, a un ancho de ventana de 864).

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

/// Alto de la píldora a la escala de referencia.
pub const CHIP_HEIGHT: f32 = 26.0;
/// Hueco entre dos píldoras a la escala de referencia.
pub const CHIP_GAP: f32 = 8.0;
const PADDING: f32 = 9.0;
const RADIUS: f32 = 10.0;
const TEXT_SIZE: f32 = 15.0;

/// Una píldora dibujada.
#[derive(Debug, Clone)]
pub struct Chip {
    pub panel: Panel,
    pub text: Text,
}

/// Ancho de una píldora cuyo texto (a 15 × `scale`) mide `text_width`.
pub fn chip_width(text_width: f32, scale: f32) -> f32 {
    (PADDING * 2.0 * scale + text_width).ceil()
}

/// La píldora en `bounds`. `scale` lleva las medidas de referencia al tamaño real; `selected` es la
/// categoría elegida y `hovered`, la que tiene el cursor encima. `dark` es el tema.
pub fn chip(
    bounds: Rect,
    label: &str,
    selected: bool,
    hovered: bool,
    dark: bool,
    scale: f32,
) -> Chip {
    let alpha = match (selected, hovered) {
        (true, _) => 150,
        (false, true) => 110,
        (false, false) => 70,
    };
    let ink = if dark {
        Color::rgba(255, 255, 255, 215)
    } else {
        Color::rgba(24, 14, 0, 165)
    };
    let tint = Color::rgba(255, 255, 255, alpha);
    Chip {
        panel: Panel {
            bounds,
            corner_radius: RADIUS * scale,
            border_width: 0.0,
            tint,
            border: tint,
        },
        text: Text {
            x: bounds.x + bounds.width / 2.0,
            center_y: bounds.y + bounds.height / 2.0,
            content: label.to_owned(),
            size: TEXT_SIZE * scale,
            is_bold: false,
            color: ink,
            align: TextAlign::Center,
        },
    }
}

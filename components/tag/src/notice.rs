//! El aviso: una cápsula teñida con un punto del color de lo que avisa.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

pub const NOTICE_HEIGHT: f32 = 24.0;
const PADDING: f32 = 10.0;
const DOT: f32 = 7.0;
const GAP: f32 = 6.0;
const TEXT_SIZE: f32 = 12.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoticeKind {
    /// Algo en pruebas.
    #[default]
    Test,
    /// Algo recién llegado.
    New,
    /// Algo que falla.
    Error,
}

/// La cápsula, su punto y el texto.
#[derive(Debug, Clone)]
pub struct Notice {
    pub panel: Panel,
    pub dot: Panel,
    pub text: Text,
}

/// Ancho de un aviso cuyo texto (en negrita, a 12) mide `text_width`.
pub fn notice_width(text_width: f32) -> f32 {
    (PADDING * 2.0 + DOT + GAP + text_width).ceil()
}

/// El aviso en `bounds`; `dark` elige los colores para fondo oscuro.
pub fn notice(bounds: Rect, label: &str, kind: NoticeKind, dark: bool) -> Notice {
    let (base, ink, light_ink) = match kind {
        NoticeKind::Test => ((255, 149, 0), (138, 74, 0), (255, 200, 120)),
        NoticeKind::New => ((0, 122, 255), (0, 74, 160), (150, 200, 255)),
        NoticeKind::Error => ((255, 59, 48), (160, 22, 15), (255, 160, 155)),
    };
    let color = |(r, g, b): (u8, u8, u8), alpha| Color::rgba(r, g, b, alpha);
    let round = |bounds: Rect, tint, border, border_width| Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width,
        tint,
        border,
    };
    let solid = color(base, 255);
    let middle = bounds.y + bounds.height / 2.0;
    Notice {
        panel: round(
            bounds,
            color(base, if dark { 62 } else { 46 }),
            color(base, 90),
            1.0,
        ),
        dot: round(
            Rect {
                x: bounds.x + PADDING,
                y: middle - DOT / 2.0,
                width: DOT,
                height: DOT,
            },
            solid,
            solid,
            0.0,
        ),
        text: Text {
            x: bounds.x + PADDING + DOT + GAP,
            center_y: middle,
            content: label.to_owned(),
            size: TEXT_SIZE,
            is_bold: true,
            color: color(if dark { light_ink } else { ink }, 255),
            align: TextAlign::Left,
        },
    }
}

//! El contador de avisos sobre la esquina de un icono.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

/// Lado del icono para el que están pensadas las medidas.
const ICON: f32 = 64.0;
const HEIGHT: f32 = 22.0;
const DIGIT: f32 = 8.0;
const TEXT_SIZE: f32 = 13.0;
/// Cuánto se mete el centro desde la esquina del icono.
const INSET: f32 = 5.0;
const RED: Color = Color::rgba(255, 59, 48, 255);

/// El óvalo y su número.
#[derive(Debug, Clone)]
pub struct Badge {
    pub panel: Panel,
    pub text: Text,
}

/// El contador de `count` avisos sobre `icon`; sin avisos no hay contador.
/// `pop` lo agranda (0 es su tamaño normal) para el saltito al subir.
pub fn badge(count: u32, icon: Rect, pop: f32) -> Option<Badge> {
    if count == 0 {
        return None;
    }
    let label = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let scale = icon.width / ICON * (1.0 + pop);
    let height = HEIGHT * scale;
    let width = (label.len() as f32 * DIGIT + 12.0).max(HEIGHT) * scale;
    let inset = INSET * icon.width / ICON;
    let (x, y) = (icon.x + icon.width - inset, icon.y + inset);
    Some(Badge {
        panel: Panel {
            bounds: Rect {
                x: x - width / 2.0,
                y: y - height / 2.0,
                width,
                height,
            },
            corner_radius: height / 2.0,
            border_width: 0.0,
            tint: RED,
            border: RED,
        },
        text: Text {
            x,
            center_y: y,
            content: label,
            size: TEXT_SIZE * scale,
            is_bold: true,
            color: Color::rgba(255, 255, 255, 255),
            align: TextAlign::Center,
        },
    })
}

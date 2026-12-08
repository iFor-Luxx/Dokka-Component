//! El consejo: una tarjeta con título, texto y ✕ que señala desde arriba la
//! función que explica. Medido de la imagen de la guía de Apple.

use dokka_scene::{Color, Rect, Text, TextAlign};
use dokka_theme::Theme;

/// Cuánto tarda en ofrecerse solo, desde que se ve lo que explica.
pub const TIP_DELAY: f32 = 0.6;
const WIDTH: f32 = 318.0;
pub const TIP_RADIUS: f32 = 22.0;
const PADDING: f32 = 18.0;
/// Centro del título y de la primera línea, y paso entre líneas.
const TITLE: f32 = 24.0;
const FIRST_LINE: f32 = 45.0;
const LINE: f32 = 17.0;
const BOTTOM: f32 = 24.0;
/// Botón de cerrar: lado y distancia de su centro a la esquina de arriba.
const CLOSE_SIDE: f32 = 21.0;
const CLOSE_CENTER: (f32, f32) = (22.0, 22.0);
/// Punta: media base, cuánto sale y separación de lo que señala.
const HALF: f32 = 15.0;
const DEPTH: f32 = 10.0;
const GAP: f32 = 4.0;
/// Silueta de media punta, medida sobre la ilustración de popovers de Apple.
const PROFILE: [f32; 17] = [
    0.0, 0.6, 1.5, 3.0, 5.0, 8.0, 12.0, 17.0, 22.0, 27.0, 32.0, 37.0, 41.8, 45.8, 49.0, 51.2, 52.0,
];
const STEPS: usize = 10;

/// Un consejo colocado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tip {
    pub bounds: Rect,
    /// Vértice de la punta.
    pub tip: (f32, f32),
}

/// Encima de `anchor`, centrado en él sin salirse de `screen_width`, para un
/// texto de `lines` líneas.
pub fn tip_above(anchor: Rect, lines: usize, screen_width: f32) -> Tip {
    let height = FIRST_LINE + LINE * lines.saturating_sub(1) as f32 + BOTTOM;
    let center = anchor.x + anchor.width / 2.0;
    let x = (center - WIDTH / 2.0).min(screen_width - WIDTH).max(0.0);
    let point = anchor.y - GAP;
    Tip {
        bounds: Rect {
            x,
            y: point - DEPTH - height,
            width: WIDTH,
            height,
        },
        tip: (center, point),
    }
}

/// Zona del botón de cerrar.
pub fn tip_close(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + bounds.width - CLOSE_CENTER.0 - CLOSE_SIDE / 2.0,
        y: bounds.y + CLOSE_CENTER.1 - CLOSE_SIDE / 2.0,
        width: CLOSE_SIDE,
        height: CLOSE_SIDE,
    }
}

/// Título y líneas del texto, estas más apagadas.
pub fn tip_texts(theme: &Theme, bounds: Rect, title: &str, lines: &[&str]) -> Vec<Text> {
    let text = |content: &str, y: f32, size: f32, is_bold: bool, color: Color| Text {
        x: bounds.x + PADDING,
        center_y: bounds.y + y,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align: TextAlign::Left,
    };
    let strong = theme.tooltip.text;
    let soft = Color {
        alpha: 140,
        ..strong
    };
    let mut texts = vec![text(title, TITLE, 15.0, true, strong)];
    texts.extend(
        lines
            .iter()
            .enumerate()
            .map(|(i, line)| text(line, FIRST_LINE + LINE * i as f32, 13.0, false, soft)),
    );
    texts
}

/// Contorno en una sola pieza, en el sentido de las agujas del reloj.
pub fn tip_outline(tip: Tip) -> Vec<(f32, f32)> {
    let b = tip.bounds;
    let radius = TIP_RADIUS.min(b.height / 2.0);
    let (left, top) = (b.x, b.y);
    let (right, bottom) = (left + b.width, top + b.height);
    let mut out = Vec::new();
    let corner = |out: &mut Vec<(f32, f32)>, x: f32, y: f32, from: f32| {
        for step in 0..=STEPS {
            let turns = from + 0.25 * step as f32 / STEPS as f32;
            let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
            out.push((x + radius * cos, y + radius * sin));
        }
    };
    corner(&mut out, left + radius, top + radius, 0.5);
    corner(&mut out, right - radius, top + radius, 0.75);
    corner(&mut out, right - radius, bottom - radius, 0.0);
    // La punta, de derecha a izquierda.
    let last = PROFILE.len() - 1;
    for step in 0..=last * 2 {
        let index = if step <= last { step } else { last * 2 - step };
        let along = HALF * (step as f32 / last as f32 - 1.0);
        let rise = PROFILE.get(index).map_or(0.0, |rise| rise / 52.0);
        out.push((tip.tip.0 - along, bottom + DEPTH * rise));
    }
    corner(&mut out, left + radius, bottom - radius, 0.25);
    out
}

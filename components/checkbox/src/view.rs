//! Medidas, colores y trazos tomados de las imágenes de la guía de Apple
//! (developer.apple.com, "Toggles").

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

use crate::CheckState;

const BLUE: Color = Color::rgba(10, 141, 255, 255);
/// El botón de opción elegido es de un azul algo más claro.
const RADIO_BLUE: Color = Color::rgba(56, 162, 255, 255);
const WHITE: Color = Color::rgba(255, 255, 255, 255);
/// Gris de lo no marcado: la tinta del texto muy tenue, sin borde.
const OFF_ALPHA: u8 = 14;
const OFF_ALPHA_DARK: u8 = 36;

/// Trazo con las puntas redondas, en un lienzo de 100.
fn stroke(points: &[(f32, f32)], width: f32) -> Vec<Shape> {
    let mut shapes: Vec<Shape> = points
        .windows(2)
        .map(|pair| Shape::Line {
            from: pair[0],
            to: pair[1],
            width,
            color: WHITE,
        })
        .collect();
    shapes.extend(points.iter().map(|&(x, y)| Shape::Circle {
        x,
        y,
        radius: width / 2.0,
        color: WHITE,
    }));
    shapes
}

/// La caja de la casilla o el círculo del botón de opción, con su relleno.
fn control(theme: &Theme, x: f32, center_y: f32, radius: f32, fill: Option<Color>) -> Panel {
    let side = measures::CHECK_SIDE;
    let ink = theme.installer.text;
    let off = Color {
        alpha: if ink.red > 128 {
            OFF_ALPHA_DARK
        } else {
            OFF_ALPHA
        },
        ..ink
    };
    let tint = fill.unwrap_or(off);
    Panel {
        bounds: Rect {
            x,
            y: center_y - side / 2.0,
            width: side,
            height: side,
        },
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

fn mark(theme: &Theme, bounds: Rect, shapes: Vec<Shape>) -> Icon {
    Icon {
        x: bounds.x,
        y: bounds.y,
        side: bounds.width,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}

fn label_text(theme: &Theme, x: f32, center_y: f32, label: &str) -> Text {
    Text {
        x: x + measures::CHECK_SIDE + measures::CHECK_GAP,
        center_y,
        content: label.to_owned(),
        size: measures::CHECK_TEXT_SIZE,
        is_bold: false,
        color: theme.installer.text,
        align: TextAlign::Left,
    }
}

/// La casilla (borde izquierdo en `x`, centrada en `center_y`), la marca o el
/// guion si los lleva, y el texto.
pub fn checkbox(
    theme: &Theme,
    x: f32,
    center_y: f32,
    label: &str,
    state: CheckState,
) -> (Panel, Option<Icon>, Text) {
    let fill = (state != CheckState::Off).then_some(BLUE);
    let panel = control(theme, x, center_y, measures::CHECK_RADIUS, fill);
    let shapes = match state {
        CheckState::Off => None,
        CheckState::On => Some(stroke(&[(27.0, 53.0), (43.0, 71.0), (73.0, 29.0)], 11.0)),
        CheckState::Mixed => Some(stroke(&[(31.0, 50.0), (69.0, 50.0)], 12.5)),
    };
    let icon = shapes.map(|shapes| mark(theme, panel.bounds, shapes));
    (panel, icon, label_text(theme, x, center_y, label))
}

/// El botón de opción, su punto si es el elegido, y el texto.
pub fn radio_button(
    theme: &Theme,
    x: f32,
    center_y: f32,
    label: &str,
    selected: bool,
) -> (Panel, Option<Icon>, Text) {
    let fill = selected.then_some(RADIO_BLUE);
    let panel = control(theme, x, center_y, measures::CHECK_SIDE / 2.0, fill);
    let dot = selected.then(|| {
        let shape = Shape::Circle {
            x: 50.0,
            y: 50.0,
            radius: 15.6,
            color: WHITE,
        };
        mark(theme, panel.bounds, vec![shape])
    });
    (panel, dot, label_text(theme, x, center_y, label))
}

/// `true` si el punto cae en el control o en su texto, de ancho `text_width`
/// (medido por tu renderizador). Vale para la casilla y el botón de opción.
pub fn checkbox_hit(x: f32, center_y: f32, text_width: f32, px: f32, py: f32) -> bool {
    let width = measures::CHECK_SIDE + measures::CHECK_GAP + text_width;
    px >= x && px < x + width && (py - center_y).abs() <= measures::CHECK_ROW / 2.0
}

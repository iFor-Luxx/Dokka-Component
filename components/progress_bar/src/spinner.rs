//! Indicador giratorio de macOS: ocho rayos cuyo tono va dando la vuelta, para
//! cuando no se sabe cuánto falta.

use std::f32::consts::TAU;
use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Rect, Shape};
use dokka_theme::Theme;

const SPOKES: u8 = 8;
/// Segundos que tarda una vuelta.
const TURN_SECONDS: f32 = 0.8;
/// Dónde empieza y acaba cada rayo, desde el centro, y su grosor (lienzo de 100).
const INNER: f32 = 24.0;
const OUTER: f32 = 43.0;
const THICKNESS: f32 = 10.0;

/// El indicador tras `seconds` girando; pide otro fotograma mientras se vea.
pub fn progress_spinner(theme: &Theme, bounds: Rect, seconds: f32) -> Icon {
    let turn = (seconds / TURN_SECONDS).rem_euclid(1.0);
    // Avanza a saltos de un rayo, como el de macOS.
    let head = (turn * f32::from(SPOKES)) as u8 % SPOKES;
    let mut shapes = Vec::new();
    for spoke in 0..SPOKES {
        // Cuántos pasos hace que pasó la cabeza por este rayo.
        let age = (head + SPOKES - spoke) % SPOKES;
        let color = mix(
            theme.updates.secondary,
            theme.updates.ring_track,
            f32::from(age) / f32::from(SPOKES - 1),
        );
        let angle = f32::from(spoke) / f32::from(SPOKES) * TAU;
        let at = |radius: f32| (50.0 + radius * angle.sin(), 50.0 - radius * angle.cos());
        let (from, to) = (at(INNER), at(OUTER));
        shapes.push(Shape::Line {
            from,
            to,
            width: THICKNESS,
            color,
        });
        shapes.extend([from, to].map(|(x, y)| Shape::Circle {
            x,
            y,
            radius: THICKNESS / 2.0,
            color,
        }));
    }
    crate::icon::icon(
        theme,
        bounds,
        IconImage::Drawing(Arc::new(Drawing { shapes })),
    )
}

/// Color intermedio, de `from` (0) a `to` (1).
fn mix(from: Color, to: Color, amount: f32) -> Color {
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount) as u8;
    Color::rgba(
        channel(from.red, to.red),
        channel(from.green, to.green),
        channel(from.blue, to.blue),
        255,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spinner_steps_and_comes_back_after_a_turn() {
        let theme = dokka_theme::light();
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 32.0,
            height: 32.0,
        };
        let at = |seconds| progress_spinner(&theme, bounds, seconds).image;
        assert_ne!(at(0.0), at(0.11));
        assert_eq!(at(0.0), at(0.01));
        assert_eq!(at(0.0), at(TURN_SECONDS * 3.0 + 0.01));
    }
}

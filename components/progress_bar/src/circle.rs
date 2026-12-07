//! Progreso circular: un aro gris que se llena en azul desde arriba, en el
//! sentido del reloj.

use std::f32::consts::TAU;
use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Rect, Shape};
use dokka_theme::Theme;

/// Radio del aro y su grosor, en el lienzo de 100.
const RADIUS: f32 = 41.0;
const THICKNESS: f32 = 14.0;
/// Puntos que forman una vuelta: tan juntos que se ven como un trazo.
const DOTS: u16 = 240;
/// Sin porcentaje: cuánto del aro ocupa el trozo y lo que tarda en dar la vuelta.
const BUSY_LENGTH: f32 = 0.25;
const BUSY_TURN_SECONDS: f32 = 1.0;

/// El aro dentro de `bounds` (se usa su lado menor). `fraction` va de 0 a 1.
pub fn progress_circle(theme: &Theme, bounds: Rect, fraction: f32) -> Icon {
    let fraction = fraction.clamp(0.0, 1.0);
    let mut shapes = Vec::new();
    arc(&mut shapes, 0.0, 1.0, theme.updates.ring_track);
    if fraction > 0.0 {
        arc(&mut shapes, 0.0, fraction, theme.updates.accent);
    }
    crate::icon::icon(
        theme,
        bounds,
        IconImage::Drawing(Arc::new(Drawing { shapes })),
    )
}

/// El aro sin porcentaje: un trozo que da vueltas. `seconds` es lo que lleva;
/// pide otro fotograma mientras se vea.
pub fn progress_circle_busy(theme: &Theme, bounds: Rect, seconds: f32) -> Icon {
    let start = (seconds / BUSY_TURN_SECONDS).rem_euclid(1.0);
    let mut shapes = Vec::new();
    arc(&mut shapes, 0.0, 1.0, theme.updates.ring_track);
    arc(&mut shapes, start, BUSY_LENGTH, theme.updates.accent);
    crate::icon::icon(
        theme,
        bounds,
        IconImage::Drawing(Arc::new(Drawing { shapes })),
    )
}

/// Arco con las puntas redondas, desde `start` y de largo `fraction` (en vueltas).
fn arc(shapes: &mut Vec<Shape>, start: f32, fraction: f32, color: Color) {
    let last = (f32::from(DOTS) * fraction).round() as u16;
    shapes.extend((0..=last).map(|dot| {
        let angle = (start + f32::from(dot) / f32::from(DOTS)) * TAU;
        Shape::Circle {
            x: 50.0 + RADIUS * angle.sin(),
            y: 50.0 - RADIUS * angle.cos(),
            radius: THICKNESS / 2.0,
            color,
        }
    }));
}

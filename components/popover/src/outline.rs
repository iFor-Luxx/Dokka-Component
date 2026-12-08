//! Contorno del popover en una sola pieza: la base de la punta se une en curva
//! con el borde y el vértice va redondeado.

use dokka_scene::{Pointer, PointerSide, Rect};

use super::popover::POPOVER_RADIUS;

/// Tramos con los que se aproxima cada esquina.
const STEPS: usize = 10;
/// Media base de la punta.
const HALF: f32 = 21.0;
/// Silueta de media punta, medida sobre la ilustración de popovers de Apple:
/// la altura en cada paso desde donde nace hasta el vértice (52).
const PROFILE: [f32; 17] = [
    0.0, 0.6, 1.5, 3.0, 5.0, 8.0, 12.0, 17.0, 22.0, 27.0, 32.0, 37.0, 41.8, 45.8, 49.0, 51.2, 52.0,
];

type Point = (f32, f32);

/// Un cuarto de círculo desde el ángulo `from` (en vueltas, 0 a la derecha).
fn corner(out: &mut Vec<Point>, center: Point, radius: f32, from: f32) {
    for step in 0..=STEPS {
        let turns = from + 0.25 * step as f32 / STEPS as f32;
        let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
        out.push((center.0 + radius * cos, center.1 + radius * sin));
    }
}

/// La punta en un lado: `down` es hacia dónde avanza el contorno y `outward`
/// hacia dónde sale.
fn tip(out: &mut Vec<Point>, x: f32, pointer: Pointer, down: f32, outward: f32) {
    let last = PROFILE.len() - 1;
    for step in 0..=last * 2 {
        // De un extremo de la base al otro; la segunda mitad es el espejo.
        let index = if step <= last { step } else { last * 2 - step };
        let along = HALF * (step as f32 / last as f32 - 1.0);
        let rise = PROFILE.get(index).map_or(0.0, |rise| rise / 52.0);
        out.push((
            x + outward * pointer.height * rise,
            pointer.center_y + down * along,
        ));
    }
}

/// Puntos del contorno, en el sentido de las agujas del reloj. Sin punta (o con
/// una que no sea lateral) es un rectángulo redondeado.
pub fn popover_outline(bounds: Rect, pointer: Option<Pointer>) -> Vec<(f32, f32)> {
    let radius = POPOVER_RADIUS
        .min(bounds.width / 2.0)
        .min(bounds.height / 2.0);
    let (left, top) = (bounds.x, bounds.y);
    let (right, bottom) = (left + bounds.width, top + bounds.height);
    let on = |side| pointer.filter(|p| p.side == side);
    let mut out = Vec::new();
    corner(&mut out, (left + radius, top + radius), radius, 0.5);
    corner(&mut out, (right - radius, top + radius), radius, 0.75);
    if let Some(p) = on(PointerSide::Right) {
        tip(&mut out, right, p, 1.0, 1.0);
    }
    corner(&mut out, (right - radius, bottom - radius), radius, 0.0);
    corner(&mut out, (left + radius, bottom - radius), radius, 0.25);
    if let Some(p) = on(PointerSide::Left) {
        tip(&mut out, left, p, -1.0, -1.0);
    }
    out
}

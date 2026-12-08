//! Contorno del menú con su punta, en una sola pieza: la base de la punta se
//! une en curva con el borde y el vértice va redondeado, como en macOS.

use dokka_scene::{Pointer, PointerSide, Rect};
use dokka_theme::menu as measures;

/// Tramos con los que se aproxima cada esquina.
const STEPS: usize = 8;
/// Silueta de media punta, medida sobre la ilustración de popovers de Apple:
/// la altura en cada paso desde donde nace hasta el vértice (52). La base entra
/// en curva, el lado es recto y el vértice, redondo.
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

/// La punta sobre un borde: `along` sigue el sentido del contorno y `out_of`
/// sale del panel.
fn tip(out: &mut Vec<Point>, base: Point, along: Point, out_of: Point, height: f32) {
    let last = PROFILE.len() - 1;
    for step in 0..=last * 2 {
        // De un extremo de la base al otro; la segunda mitad es el espejo.
        let index = if step <= last { step } else { last * 2 - step };
        let t = measures::POINTER_HALF_WIDTH * (step as f32 / last as f32 - 1.0);
        let d = height * PROFILE.get(index).map_or(0.0, |rise| rise / 52.0);
        out.push((
            base.0 + along.0 * t + out_of.0 * d,
            base.1 + along.1 * t + out_of.1 * d,
        ));
    }
}

/// Puntos del contorno, en el sentido de las agujas del reloj. Sin punta es un
/// rectángulo redondeado.
pub fn menu_outline(bounds: Rect, pointer: Option<Pointer>) -> Vec<(f32, f32)> {
    let radius = measures::CORNER_RADIUS
        .min(bounds.width / 2.0)
        .min(bounds.height / 2.0);
    let (left, top) = (bounds.x, bounds.y);
    let (right, bottom) = (left + bounds.width, top + bounds.height);
    let on = |side| pointer.filter(|p| p.side == side);
    let mut out = Vec::new();
    corner(&mut out, (left + radius, top + radius), radius, 0.5);
    corner(&mut out, (right - radius, top + radius), radius, 0.75);
    if let Some(p) = on(PointerSide::Right) {
        tip(
            &mut out,
            (right, p.center_y),
            (0.0, 1.0),
            (1.0, 0.0),
            p.height,
        );
    }
    corner(&mut out, (right - radius, bottom - radius), radius, 0.0);
    if let Some(p) = on(PointerSide::Bottom) {
        tip(
            &mut out,
            (p.center_x, bottom),
            (-1.0, 0.0),
            (0.0, 1.0),
            p.height,
        );
    }
    corner(&mut out, (left + radius, bottom - radius), radius, 0.25);
    if let Some(p) = on(PointerSide::Left) {
        tip(
            &mut out,
            (left, p.center_y),
            (0.0, -1.0),
            (-1.0, 0.0),
            p.height,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tip_reaches_exactly_its_height() {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        };
        let pointer = Pointer {
            center_x: 100.0,
            center_y: 0.0,
            height: 12.0,
            side: PointerSide::Bottom,
        };
        let lowest = menu_outline(bounds, Some(pointer))
            .iter()
            .fold(0.0f32, |low, p| low.max(p.1));
        assert!((lowest - 112.0).abs() < 0.2);
    }
}

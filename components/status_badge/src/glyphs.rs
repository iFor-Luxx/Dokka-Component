//! El círculo con su check o su "!", en un lienzo de 100.

use dokka_scene::{Color, Drawing, Shape};

use crate::StatusKind;

/// Fondo primero y glifo encima, encogido a `scale` desde el centro.
pub(crate) fn drawing(kind: StatusKind, fill: Color, ink: Color, scale: f32) -> Drawing {
    let at = |x: f32, y: f32| (50.0 + (x - 50.0) * scale, 50.0 + (y - 50.0) * scale);
    let line = |from: (f32, f32), to: (f32, f32), width: f32| Shape::Line {
        from: at(from.0, from.1),
        to: at(to.0, to.1),
        width: width * scale,
        color: ink,
    };
    let mut shapes = vec![Shape::Circle {
        x: 50.0,
        y: 50.0,
        radius: 50.0,
        color: fill,
    }];
    match kind {
        StatusKind::Success => {
            shapes.push(line((28.0, 54.0), (44.0, 70.0), 9.0));
            shapes.push(line((44.0, 70.0), (74.0, 32.0), 9.0));
        }
        StatusKind::Warning => {
            let (x, y) = at(50.0, 74.0);
            shapes.push(line((50.0, 28.0), (50.0, 58.0), 10.0));
            shapes.push(Shape::Circle {
                x,
                y,
                radius: 6.0 * scale,
                color: ink,
            });
        }
    }
    Drawing { shapes }
}

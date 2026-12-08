//! Anterior, reproducir, pausar y siguiente en relleno, como los de Music Panel,
//! en lienzos de 100×100.

use dokka_scene::{Color, Drawing, Shape};

fn triangle(points: [(f32, f32); 3], color: Color) -> Shape {
    Shape::Triangle { points, color }
}

pub(super) fn play(color: Color) -> Drawing {
    Drawing {
        shapes: vec![triangle([(24.0, 12.0), (90.0, 50.0), (24.0, 88.0)], color)],
    }
}

pub(super) fn pause(color: Color) -> Drawing {
    let bar = |x| Shape::RoundedRect {
        x,
        y: 12.0,
        width: 22.0,
        height: 76.0,
        radius: 6.0,
        color,
    };
    Drawing {
        shapes: vec![bar(21.0), bar(57.0)],
    }
}

/// Dos triángulos; `forward` los apunta a la derecha.
pub(super) fn skip(color: Color, forward: bool) -> Drawing {
    let shapes = [4.0, 48.0]
        .into_iter()
        .map(|x| {
            let (base, tip) = if forward {
                (x, x + 48.0)
            } else {
                (x + 48.0, x)
            };
            triangle([(base, 22.0), (tip, 50.0), (base, 78.0)], color)
        })
        .collect();
    Drawing { shapes }
}

//! La carátula y los dibujos de los botones, en lienzos de 100×100.

use dokka_scene::{Color, Drawing, Shape};

fn triangle(points: [(f32, f32); 3], color: Color) -> Shape {
    Shape::Triangle { points, color }
}

fn bar(x: f32, width: f32, color: Color) -> Shape {
    Shape::RoundedRect {
        x,
        y: 18.0,
        width,
        height: 64.0,
        radius: width / 3.0,
        color,
    }
}

pub(crate) fn play(color: Color) -> Drawing {
    Drawing {
        shapes: vec![triangle([(24.0, 14.0), (86.0, 50.0), (24.0, 86.0)], color)],
    }
}

pub(crate) fn pause(color: Color) -> Drawing {
    Drawing {
        shapes: vec![bar(24.0, 18.0, color), bar(58.0, 18.0, color)],
    }
}

/// Dos triángulos; `forward` los apunta a la derecha.
pub(crate) fn skip(color: Color, forward: bool) -> Drawing {
    let shapes = [8.0, 50.0]
        .into_iter()
        .map(|x| {
            let (base, tip) = if forward {
                (x, x + 42.0)
            } else {
                (x + 42.0, x)
            };
            triangle([(base, 26.0), (tip, 50.0), (base, 74.0)], color)
        })
        .collect();
    Drawing { shapes }
}

/// Carátula de muestra: un cielo con un sol y dos lomas con esos colores.
pub(crate) fn art([sky, sun, hill]: [Color; 3]) -> Drawing {
    let circle = |x, y, radius, color| Shape::Circle {
        x,
        y,
        radius,
        color,
    };
    Drawing {
        shapes: vec![
            Shape::RoundedRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
                radius: 12.0,
                color: sky,
            },
            circle(66.0, 34.0, 16.0, sun),
            triangle([(2.0, 90.0), (36.0, 46.0), (74.0, 90.0)], hill),
            triangle([(38.0, 90.0), (68.0, 58.0), (98.0, 90.0)], hill),
            Shape::RoundedRect {
                x: 0.0,
                y: 86.0,
                width: 100.0,
                height: 14.0,
                radius: 7.0,
                color: hill,
            },
        ],
    }
}

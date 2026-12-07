//! Dibujos del cielo, en un lienzo de 100×100.

use std::f32::consts::TAU;

use dokka_scene::{Color, Drawing, Shape};

/// Cómo está el cielo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sky {
    /// Despejado.
    #[default]
    Sunny,
    /// Sol con nubes.
    PartlyCloudy,
    /// Nublado.
    Cloudy,
    /// Lluvia.
    Rain,
}

fn circle(x: f32, y: f32, radius: f32, color: Color) -> Shape {
    Shape::Circle {
        x,
        y,
        radius,
        color,
    }
}

fn sun(shapes: &mut Vec<Shape>, (x, y): (f32, f32), radius: f32, color: Color) {
    shapes.push(circle(x, y, radius, color));
    for ray in 0..8u8 {
        let angle = f32::from(ray) / 8.0 * TAU;
        let at = |length: f32| (x + angle.cos() * length, y + angle.sin() * length);
        shapes.push(Shape::Line {
            from: at(radius * 1.4),
            to: at(radius * 1.85),
            width: radius * 0.28,
            color,
        });
    }
}

fn cloud(shapes: &mut Vec<Shape>, top: f32, color: Color) {
    shapes.push(circle(34.0, top + 30.0, 18.0, color));
    shapes.push(circle(56.0, top + 22.0, 24.0, color));
    shapes.push(circle(73.0, top + 34.0, 15.0, color));
    shapes.push(Shape::RoundedRect {
        x: 16.0,
        y: top + 28.0,
        width: 72.0,
        height: 22.0,
        radius: 11.0,
        color,
    });
}

/// El dibujo, con los colores del sol, la nube y la lluvia.
pub(crate) fn drawing(sky: Sky, [sunny, white, water]: [Color; 3]) -> Drawing {
    let mut shapes = Vec::new();
    match sky {
        Sky::Sunny => sun(&mut shapes, (50.0, 50.0), 22.0, sunny),
        Sky::PartlyCloudy => {
            sun(&mut shapes, (36.0, 34.0), 16.0, sunny);
            cloud(&mut shapes, 34.0, white);
        }
        Sky::Cloudy => cloud(&mut shapes, 22.0, white),
        Sky::Rain => {
            cloud(&mut shapes, 8.0, white);
            for x in [34.0, 52.0, 70.0] {
                shapes.push(Shape::Line {
                    from: (x, 68.0),
                    to: (x - 7.0, 86.0),
                    width: 6.0,
                    color: water,
                });
            }
        }
    }
    Drawing { shapes }
}

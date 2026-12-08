//! El triángulo de precaución.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Shape};

const YELLOW: Color = Color::rgba(255, 204, 0, 255);
const INK: Color = Color::rgba(40, 32, 0, 255);

/// Triángulo amarillo de puntas redondas con su admiración.
pub(crate) fn caution(x: f32, y: f32, side: f32) -> Icon {
    let points = [(50.0, 16.0), (88.0, 82.0), (12.0, 82.0)];
    let mut shapes = vec![Shape::Triangle {
        points,
        color: YELLOW,
    }];
    // El contorno grueso redondea las puntas.
    for (from, to) in points.into_iter().zip([points[1], points[2], points[0]]) {
        shapes.push(Shape::Line {
            from,
            to,
            width: 13.0,
            color: YELLOW,
        });
        shapes.push(Shape::Circle {
            x: from.0,
            y: from.1,
            radius: 6.5,
            color: YELLOW,
        });
    }
    shapes.push(Shape::RoundedRect {
        x: 46.0,
        y: 37.0,
        width: 8.0,
        height: 26.0,
        radius: 4.0,
        color: INK,
    });
    shapes.push(Shape::Circle {
        x: 50.0,
        y: 73.0,
        radius: 4.8,
        color: INK,
    });
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

use dokka_scene::{Color, Drawing, Shape};

/// Grosor de las ondas en el lienzo de 100.
const STROKE: f32 = 8.0;

fn wave(radius: f32, color: Color) -> impl Iterator<Item = Shape> {
    const HALF: f32 = 0.70;
    (0..=48u8).map(move |step| {
        let angle = HALF * (f32::from(step) / 24.0 - 1.0);
        Shape::Circle {
            x: 46.0 + angle.cos() * radius,
            y: 50.0 + angle.sin() * radius,
            radius: STROKE / 2.0,
            color,
        }
    })
}

/// Altavoz relleno con dos ondas. Las que el volumen no alcanza van en `faded`;
/// en silencio, una equis en su lugar.
pub(crate) fn speaker(level: f32, muted: bool, color: Color, faded: Color) -> Drawing {
    let mut shapes = vec![
        Shape::RoundedRect {
            x: 8.0,
            y: 35.0,
            width: 17.0,
            height: 30.0,
            radius: 5.0,
            color,
        },
        Shape::Triangle {
            points: [(20.0, 35.0), (49.0, 19.0), (49.0, 81.0)],
            color,
        },
        Shape::Triangle {
            points: [(20.0, 35.0), (49.0, 81.0), (20.0, 65.0)],
            color,
        },
        // Tapa la costura entre los dos triángulos.
        Shape::Line {
            from: (21.0, 36.5),
            to: (48.0, 79.5),
            width: 3.0,
            color,
        },
    ];
    if muted {
        for (from, to) in [(39.0, 61.0), (61.0, 39.0)] {
            shapes.push(Shape::Line {
                from: (62.0, from),
                to: (84.0, to),
                width: STROKE,
                color,
            });
        }
    } else {
        for (radius, from) in [(22.0, 0.0), (40.0, 0.5)] {
            let tone = if level > from { color } else { faded };
            shapes.extend(wave(radius, tone));
        }
    }
    Drawing { shapes }
}

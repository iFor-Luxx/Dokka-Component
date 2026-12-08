//! Los dibujos propios de la barra: la flecha de menú y ».

use dokka_scene::{Color, Drawing, Shape};

fn lines(points: &[[(f32, f32); 3]], width: f32, color: Color) -> Drawing {
    let line = |from, to| Shape::Line {
        from,
        to,
        width,
        color,
    };
    Drawing {
        shapes: points
            .iter()
            .flat_map(|&[a, b, c]| [line(a, b), line(b, c)])
            .collect(),
    }
}

/// Flecha hacia abajo.
pub(crate) fn chevron(color: Color) -> Drawing {
    lines(&[[(22.0, 38.0), (50.0, 66.0), (78.0, 38.0)]], 11.0, color)
}

/// Dos flechas hacia la derecha.
pub(crate) fn more(color: Color) -> Drawing {
    lines(
        &[
            [(24.0, 26.0), (48.0, 50.0), (24.0, 74.0)],
            [(54.0, 26.0), (78.0, 50.0), (54.0, 74.0)],
        ],
        9.0,
        color,
    )
}

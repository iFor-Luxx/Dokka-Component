//! La X y el chevrón, en un lienzo de 100.

use dokka_scene::{Color, Drawing, Shape};

use crate::RoundGlyph;

pub(crate) fn glyph(glyph: RoundGlyph, color: Color) -> Drawing {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 8.0,
        color,
    };
    let shapes = match glyph {
        RoundGlyph::Close => vec![
            line((30.0, 30.0), (70.0, 70.0)),
            line((70.0, 30.0), (30.0, 70.0)),
        ],
        RoundGlyph::Back => vec![
            line((62.0, 26.0), (38.0, 50.0)),
            line((38.0, 50.0), (62.0, 74.0)),
        ],
    };
    Drawing { shapes }
}

//! Piezas que comparten la lista y la tabla.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape};

pub(crate) fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

pub(crate) fn flat(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

pub(crate) fn icon(x: f32, middle: f32, side: f32, drawing: &Arc<Drawing>) -> Icon {
    Icon {
        x,
        y: middle - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::clone(drawing))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// Un trazo de tres puntos en un lienzo de 100.
pub(crate) fn stroke(
    x: f32,
    middle: f32,
    side: f32,
    points: [(f32, f32); 3],
    color: Color,
) -> Icon {
    let [a, b, c] = points;
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 13.0,
        color,
    };
    let drawing = Arc::new(Drawing {
        shapes: vec![line(a, b), line(b, c)],
    });
    icon(x, middle, side, &drawing)
}

pub(crate) const RIGHT: [(f32, f32); 3] = [(34.0, 18.0), (68.0, 50.0), (34.0, 82.0)];
pub(crate) const DOWN: [(f32, f32); 3] = [(18.0, 34.0), (50.0, 68.0), (82.0, 34.0)];
pub(crate) const UP: [(f32, f32); 3] = [(18.0, 66.0), (50.0, 32.0), (82.0, 66.0)];
pub(crate) const CHECK: [(f32, f32); 3] = [(12.0, 54.0), (38.0, 80.0), (88.0, 22.0)];

/// Lo que de `area` asoma por `clip`, si asoma algo.
pub(crate) fn seen(area: Rect, clip: Rect) -> Option<Rect> {
    let top = area.y.max(clip.y);
    let bottom = (area.y + area.height).min(clip.y + clip.height);
    (bottom > top).then_some(Rect {
        y: top,
        height: bottom - top,
        ..area
    })
}

/// Corta con puntos suspensivos lo que no cabe. El componente no mide la
/// letra: calcula con el ancho medio de un carácter.
pub(crate) fn fit(text: &str, width: f32, size: f32) -> String {
    let most = (width / (size * 0.52)).max(1.0) as usize;
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(most.saturating_sub(1)).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

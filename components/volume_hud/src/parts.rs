use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect};

/// Barra plana de extremos redondos.
pub(crate) fn bar(x: f32, center_y: f32, width: f32, height: f32, color: Color) -> Panel {
    Panel {
        bounds: Rect {
            x,
            y: center_y - height / 2.0,
            width,
            height,
        },
        corner_radius: height.min(width) / 2.0,
        border_width: 0.0,
        tint: color,
        border: Color::rgba(0, 0, 0, 0),
    }
}

/// Icono de lado `side` centrado en (`x`, `y`).
pub(crate) fn icon(x: f32, y: f32, side: f32, drawing: Drawing) -> Icon {
    Icon {
        x: x - side / 2.0,
        y: y - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: side / 2.0,
    }
}

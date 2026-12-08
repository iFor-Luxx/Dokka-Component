use dokka_scene::{Color, Icon, Panel, Rect, Text};

/// Una capa a pintar, en orden.
#[derive(Debug, Clone)]
pub enum Layer {
    Panel(Panel),
    Icon(Icon),
    Text(Text),
    /// Trozos que se recortan a un rectángulo redondeado: barras de degradado.
    Clip {
        bounds: Rect,
        radius: f32,
        panels: Vec<Panel>,
    },
}

pub(crate) fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

pub(crate) fn solid(bounds: Rect, radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

pub(crate) fn ringed(bounds: Rect, radius: f32, tint: Color, border: Color, width: f32) -> Layer {
    Layer::Panel(Panel {
        bounds,
        corner_radius: radius,
        border_width: width,
        tint,
        border,
    })
}

pub(crate) fn grow(bounds: Rect, by: f32) -> Rect {
    rect(
        bounds.x - by,
        bounds.y - by,
        bounds.width + by * 2.0,
        bounds.height + by * 2.0,
    )
}

/// El tablero que se ve a través de un color transparente.
pub(crate) fn checker(bounds: Rect, side: f32) -> Vec<Panel> {
    let mut panels = vec![solid(bounds, 0.0, Color::rgba(255, 255, 255, 255))];
    let columns = (bounds.width / side).ceil() as usize;
    let rows = (bounds.height / side).ceil() as usize;
    for row in 0..rows {
        for column in (row % 2..columns).step_by(2) {
            let x = bounds.x + column as f32 * side;
            let y = bounds.y + row as f32 * side;
            panels.push(solid(rect(x, y, side, side), 0.0, Color::rgba(0, 0, 0, 40)));
        }
    }
    panels
}

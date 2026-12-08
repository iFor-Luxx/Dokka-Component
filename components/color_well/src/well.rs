//! La casilla de color.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Rect, Shape};
use dokka_theme::Theme;

use crate::layer::{Layer, checker, grow, rect, ringed, solid};

pub const WELL_WIDTH: f32 = 48.0;
pub const WELL_HEIGHT: f32 = 28.0;
const RADIUS: f32 = 9.0;
const INSET: f32 = 3.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WellState {
    /// Su selector está abierto.
    pub active: bool,
    pub hovered: bool,
    /// Se está arrastrando un color encima.
    pub target: bool,
    /// Enseña la flecha del globo de muestras al pasar el cursor.
    pub chevron: bool,
}

fn arrow(center: (f32, f32)) -> Icon {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 14.0,
        color: Color::rgba(255, 255, 255, 255),
    };
    Icon {
        x: center.0 - 5.0,
        y: center.1 - 5.0,
        side: 10.0,
        image: Some(IconImage::Drawing(Arc::new(Drawing {
            shapes: vec![
                line((20.0, 36.0), (50.0, 66.0)),
                line((50.0, 66.0), (80.0, 36.0)),
            ],
        }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// La casilla en `bounds` pintada de `color`.
pub fn color_well(theme: &Theme, bounds: Rect, color: Color, state: WellState) -> Vec<Layer> {
    let colors = &theme.settings;
    let ink = colors.row_text;
    let mut layers = Vec::new();
    // Activa se rodea de un filo del color del texto, sin brillos.
    if state.active || state.target {
        let alpha = if state.target { 200 } else { 110 };
        layers.push(ringed(
            grow(bounds, 3.0),
            RADIUS + 3.0,
            Color { alpha: 0, ..ink },
            Color { alpha, ..ink },
            1.5,
        ));
    }
    layers.push(ringed(bounds, RADIUS, colors.card, colors.card_border, 1.0));
    let inner = grow(bounds, -INSET);
    let mut panels = if color.alpha < 255 {
        checker(inner, 6.0)
    } else {
        Vec::new()
    };
    panels.push(solid(inner, 0.0, color));
    layers.push(Layer::Clip {
        bounds: inner,
        radius: RADIUS - INSET,
        panels,
    });
    if state.chevron && (state.hovered || state.active) {
        let side = 16.0;
        let x = bounds.x + bounds.width - INSET - side - 2.0;
        let y = bounds.y + (bounds.height - side) / 2.0;
        layers.push(Layer::Panel(solid(
            rect(x, y, side, side),
            side / 2.0,
            Color::rgba(0, 0, 0, 80),
        )));
        layers.push(Layer::Icon(arrow((x + side / 2.0, y + side / 2.0))));
    }
    layers
}

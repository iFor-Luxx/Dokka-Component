use std::sync::Arc;

use dokka_liquid::Liquid;
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape};
use dokka_theme::Theme;

/// Cuánto se aclara la cápsula pulsada.
const LIGHT: f32 = 0.18;

/// Forma del control.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StepperStyle {
    /// Dos flechas, una sobre otra (macOS).
    #[default]
    Vertical,
    /// Menos y más, uno al lado del otro (iPhone y iPad).
    Horizontal,
}

/// Cada mitad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepperSide {
    Increase,
    Decrease,
}

/// Cómo está.
#[derive(Debug, Clone, Copy, Default)]
pub struct StepperProps {
    /// Flechas arriba y abajo (Mac) o − y + (horizontal).
    pub style: StepperStyle,
    /// Ya está en el máximo: no se puede subir.
    pub at_max: bool,
    /// Ya está en el mínimo.
    pub at_min: bool,
    /// Se está usando con el teclado: lleva anillo.
    pub focused: bool,
    /// El movimiento: se hincha, se enciende y se deja jalar.
    pub liquid: Liquid,
}

/// Lo que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct StepperParts {
    /// Anillo de foco.
    pub ring: Option<Panel>,
    /// De cristal: se pinta como gota.
    pub capsule: Panel,
    pub divider: Panel,
    pub icons: [Icon; 2],
}

/// Ancho y alto.
pub fn stepper_size(style: StepperStyle) -> (f32, f32) {
    match style {
        StepperStyle::Vertical => (22.0, 34.0),
        StepperStyle::Horizontal => (88.0, 30.0),
    }
}

fn radius(style: StepperStyle) -> f32 {
    match style {
        StepperStyle::Vertical => 9.0,
        StepperStyle::Horizontal => 15.0,
    }
}

/// La mitad de `bounds` que corresponde a `side`.
fn half(style: StepperStyle, bounds: Rect, side: StepperSide) -> Rect {
    let second = side == StepperSide::Decrease;
    match style {
        // Arriba sube.
        StepperStyle::Vertical => Rect {
            y: bounds.y + if second { bounds.height / 2.0 } else { 0.0 },
            height: bounds.height / 2.0,
            ..bounds
        },
        // A la derecha sube.
        StepperStyle::Horizontal => Rect {
            x: bounds.x + if second { 0.0 } else { bounds.width / 2.0 },
            width: bounds.width / 2.0,
            ..bounds
        },
    }
}

fn flat(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

/// `from` aclarado según la luz de la pulsación.
fn lit(from: Color, glow: f32) -> Color {
    let light = |value: u8| (f32::from(value) + (255.0 - f32::from(value)) * glow * LIGHT) as u8;
    Color {
        red: light(from.red),
        green: light(from.green),
        blue: light(from.blue),
        alpha: light(from.alpha),
    }
}

/// Flecha, menos o más en un lienzo de 100.
fn glyph(style: StepperStyle, side: StepperSide, area: Rect, grown: f32, color: Color) -> Icon {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 12.0,
        color,
    };
    let shapes = match (style, side) {
        (StepperStyle::Vertical, StepperSide::Increase) => vec![
            line((18.0, 66.0), (50.0, 34.0)),
            line((50.0, 34.0), (82.0, 66.0)),
        ],
        (StepperStyle::Vertical, StepperSide::Decrease) => vec![
            line((18.0, 34.0), (50.0, 66.0)),
            line((50.0, 66.0), (82.0, 34.0)),
        ],
        (StepperStyle::Horizontal, StepperSide::Increase) => vec![
            line((12.0, 50.0), (88.0, 50.0)),
            line((50.0, 12.0), (50.0, 88.0)),
        ],
        (StepperStyle::Horizontal, StepperSide::Decrease) => {
            vec![line((12.0, 50.0), (88.0, 50.0))]
        }
    };
    // El símbolo toma solo parte del crecimiento del cuerpo.
    let size = match style {
        StepperStyle::Vertical => 11.0,
        StepperStyle::Horizontal => 13.0,
    } * (1.0 + (grown - 1.0) * 0.35);
    Icon {
        x: area.x + (area.width - size) / 2.0,
        y: area.y + (area.height - size) / 2.0,
        side: size,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// El control en `bounds`, del tamaño de [`stepper_size`].
pub fn stepper(theme: &Theme, bounds: Rect, props: &StepperProps) -> StepperParts {
    let colors = &theme.settings;
    let style = props.style;
    let body = props.liquid.bounds(bounds);
    let corner = radius(style) * body.height / bounds.height.max(1.0);
    let ink = |side| {
        let off = match side {
            StepperSide::Increase => props.at_max,
            StepperSide::Decrease => props.at_min,
        };
        Color {
            alpha: if off { 70 } else { 220 },
            ..colors.row_text
        }
    };
    let grown = body.height / bounds.height.max(1.0);
    let icon = |side| glyph(style, side, half(style, body, side), grown, ink(side));
    let divider = match style {
        StepperStyle::Vertical => Rect {
            x: body.x + 4.0,
            y: body.y + body.height / 2.0 - 0.5,
            width: body.width - 8.0,
            height: 1.0,
        },
        StepperStyle::Horizontal => Rect {
            x: body.x + body.width / 2.0 - 0.5,
            y: body.y + 7.0,
            width: 1.0,
            height: body.height - 14.0,
        },
    };
    let ring = props.focused.then(|| {
        let around = Rect {
            x: body.x - 3.0,
            y: body.y - 3.0,
            width: body.width + 6.0,
            height: body.height + 6.0,
        };
        let accent = Color {
            alpha: 110,
            ..colors.selection
        };
        flat(around, corner + 3.0, accent)
    });
    StepperParts {
        ring,
        capsule: Panel {
            bounds: body,
            corner_radius: corner,
            border_width: 1.0,
            tint: lit(colors.card, props.liquid.glow()),
            border: colors.card_border,
        },
        divider: flat(divider, 0.0, colors.divider),
        icons: [icon(StepperSide::Increase), icon(StepperSide::Decrease)],
    }
}

/// Qué lado hay bajo el punto. Alcanza un poco más allá: es un control pequeño.
pub fn stepper_hit(style: StepperStyle, bounds: Rect, x: f32, y: f32) -> Option<StepperSide> {
    let reach = 3.0;
    let inside = x >= bounds.x - reach
        && x < bounds.x + bounds.width + reach
        && y >= bounds.y - reach
        && y < bounds.y + bounds.height + reach;
    let first = match style {
        StepperStyle::Vertical => y < bounds.y + bounds.height / 2.0,
        StepperStyle::Horizontal => x >= bounds.x + bounds.width / 2.0,
    };
    inside.then_some(if first {
        StepperSide::Increase
    } else {
        StepperSide::Decrease
    })
}

/// El valor tras un paso, sin salirse de `range`.
pub fn stepper_step(value: i64, side: StepperSide, increment: i64, range: (i64, i64)) -> i64 {
    let next = match side {
        StepperSide::Increase => value.saturating_add(increment),
        StepperSide::Decrease => value.saturating_sub(increment),
    };
    next.clamp(range.0, range.1.max(range.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stops_at_the_limits() {
        let up = StepperSide::Increase;
        assert_eq!(stepper_step(5, up, 1, (1, 99)), 6);
        assert_eq!(stepper_step(95, up, 10, (1, 99)), 99);
        assert_eq!(stepper_step(1, StepperSide::Decrease, 1, (1, 99)), 1);
    }
}

//! Segmentado de varias a la vez (negrita, cursiva, subrayado…): cada opción
//! encendida se rellena de color y al pulsarla se asienta con calma.

use dokka_scene::{Color, Panel, Rect};
use dokka_theme::Theme;

use crate::segment_bounds;

const INSET: f32 = 3.0;
const FILL: Color = Color::rgba(0, 122, 255, 255);

/// La cápsula, los rellenos de las encendidas y las rayas entre apagadas.
#[derive(Debug, Clone)]
pub struct Toggles {
    pub track: Panel,
    pub fills: Vec<Panel>,
    pub dividers: Vec<Rect>,
}

fn round(bounds: Rect, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

/// `on` dice cuáles están encendidas; `pop` agranda una (índice y cuánto, con
/// 0 en reposo).
pub fn segmented_toggles(
    theme: &Theme,
    touch: Rect,
    on: &[bool],
    pop: Option<(usize, f32)>,
) -> Toggles {
    let count = on.len();
    let fills = on
        .iter()
        .enumerate()
        .filter(|(_, lit)| **lit)
        .map(|(index, _)| {
            let cell = segment_bounds(touch, index, count);
            let grow = pop.filter(|(at, _)| *at == index).map_or(0.0, |(_, by)| by);
            let width = (cell.width - INSET * 2.0) * (1.0 + grow);
            let height = (cell.height - INSET * 2.0) * (1.0 + grow);
            let bounds = Rect {
                x: cell.x + (cell.width - width) / 2.0,
                y: cell.y + (cell.height - height) / 2.0,
                width,
                height,
            };
            round(bounds, FILL)
        })
        .collect();
    let dividers = (1..count)
        .filter(|&index| !on[index - 1] && !on[index])
        .map(|index| Rect {
            x: segment_bounds(touch, index, count).x - 0.5,
            y: touch.y + touch.height * 0.28,
            width: 1.0,
            height: touch.height * 0.44,
        })
        .collect();
    Toggles {
        track: Panel {
            border_width: 1.0,
            border: theme.tray.panel_border,
            ..round(touch, theme.tray.panel)
        },
        fills,
        dividers,
    }
}

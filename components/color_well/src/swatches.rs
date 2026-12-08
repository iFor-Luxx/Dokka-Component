//! El globo rápido de muestras.

use dokka_popover::{Popover, popover_beside, popover_outline};
use dokka_scene::{Color, Rect, Size, Text, TextAlign};
use dokka_theme::Theme;

use crate::color::ColorValue;
use crate::layer::{Layer, grow, rect, ringed, solid};

const COLUMNS: usize = 8;
const ROWS: usize = 5;
const CELL: f32 = 24.0;
const GAP: f32 = 6.0;
const INSET: f32 = 14.0;
const BUTTON: f32 = 28.0;

/// La muestra `index`: la primera fila son grises y las demás, ocho tonos de
/// claro a oscuro.
pub fn swatch_color(index: usize) -> Color {
    let (row, column) = (index / COLUMNS, index % COLUMNS);
    if row == 0 {
        let grey = 255 - (column * 255 / (COLUMNS - 1)) as u8;
        return Color::rgba(grey, grey, grey, 255);
    }
    const HUES: [f32; COLUMNS] = [0.0, 0.08, 0.14, 0.33, 0.50, 0.59, 0.76, 0.92];
    const SHADES: [(f32, f32); ROWS - 1] = [(0.35, 1.0), (0.65, 1.0), (0.9, 0.92), (0.9, 0.55)];
    let hue = HUES.get(column).copied().unwrap_or_default();
    let (saturation, brightness) = SHADES.get(row - 1).copied().unwrap_or((1.0, 1.0));
    ColorValue {
        hue,
        saturation,
        brightness,
        alpha: 1.0,
    }
    .to_color()
}

/// La muestra a la que se llega con las flechas.
pub fn swatch_step(index: usize, columns: i32, rows: i32) -> usize {
    let column = (index % COLUMNS).saturating_add_signed(columns as isize);
    let row = (index / COLUMNS).saturating_add_signed(rows as isize);
    row.min(ROWS - 1) * COLUMNS + column.min(COLUMNS - 1)
}

/// El globo colocado.
#[derive(Debug, Clone)]
pub struct SwatchPopover {
    pub popover: Popover,
    /// Contorno con la punta: píntalo de cristal antes que las capas.
    pub outline: Vec<(f32, f32)>,
    pub layers: Vec<Layer>,
    /// Zona de cada muestra, en el orden de [`swatch_color`].
    pub cells: Vec<Rect>,
    /// El botón «Más colores…».
    pub more: Rect,
}

/// El globo al lado de `anchor`, con `chosen` marcada si está entre ellas.
pub fn swatch_popover(theme: &Theme, anchor: Rect, screen: Size, chosen: Color) -> SwatchPopover {
    let size = Size {
        width: INSET * 2.0 + CELL * COLUMNS as f32 + GAP * (COLUMNS - 1) as f32,
        height: INSET * 2.0 + CELL * ROWS as f32 + GAP * (ROWS - 1) as f32 + 12.0 + BUTTON,
    };
    let popover = popover_beside(size, anchor, screen);
    let at = popover.bounds;
    let ink = theme.settings.row_text;
    let mut layers = Vec::new();
    let cells: Vec<Rect> = (0..COLUMNS * ROWS)
        .map(|index| {
            let (row, column) = (index / COLUMNS, index % COLUMNS);
            rect(
                at.x + INSET + (CELL + GAP) * column as f32,
                at.y + INSET + (CELL + GAP) * row as f32,
                CELL,
                CELL,
            )
        })
        .collect();
    for (index, cell) in cells.iter().enumerate() {
        let color = swatch_color(index);
        if color == chosen {
            let clear = Color { alpha: 0, ..ink };
            layers.push(ringed(grow(*cell, 2.5), 9.5, clear, ink, 1.5));
        }
        layers.push(ringed(
            *cell,
            7.0,
            color,
            Color::rgba(128, 128, 128, 80),
            1.0,
        ));
    }
    let more = rect(
        at.x + INSET,
        at.y + at.height - INSET - BUTTON,
        at.width - INSET * 2.0,
        BUTTON,
    );
    let grey = Color { alpha: 24, ..ink };
    layers.push(Layer::Panel(solid(more, BUTTON / 2.0, grey)));
    layers.push(Layer::Text(Text {
        x: more.x + more.width / 2.0,
        center_y: more.y + BUTTON / 2.0,
        content: "Más colores…".to_owned(),
        size: 13.0,
        is_bold: false,
        color: ink,
        align: TextAlign::Center,
    }));
    SwatchPopover {
        outline: popover_outline(at, popover.pointer),
        popover,
        layers,
        cells,
        more,
    }
}

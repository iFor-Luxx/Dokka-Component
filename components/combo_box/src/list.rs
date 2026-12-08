//! La lista de debajo, del mismo ancho que la casilla.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

/// Filas que se ven a la vez; el resto, desplazando.
pub const COMBO_ROWS: usize = 6;
const ROW: f32 = 26.0;
const PADDING: f32 = 5.0;
const GAP: f32 = 4.0;
const RADIUS: f32 = 12.0;

#[derive(Debug, Clone)]
pub struct ComboList {
    /// El fondo: píntalo de cristal.
    pub panel: Panel,
    /// La fila resaltada.
    pub highlight: Option<Panel>,
    /// Los textos. Se recortan a `panel.bounds`.
    pub rows: Vec<Text>,
}

fn bounds(field: Rect, count: usize) -> Rect {
    let rows = count.min(COMBO_ROWS);
    Rect {
        x: field.x,
        y: field.y + field.height + GAP,
        width: field.width,
        height: PADDING * 2.0 + ROW * rows as f32,
    }
}

/// La lista con las opciones de `shown` desde la fila `scroll`, desplegada en
/// `open` (0 a 1). `highlighted` es una posición dentro de `shown`. `None` si
/// no hay nada que enseñar.
pub fn combo_list(
    theme: &Theme,
    field: Rect,
    options: &[&str],
    shown: &[usize],
    highlighted: Option<usize>,
    scroll: usize,
    open: f32,
) -> Option<ComboList> {
    let open = open.clamp(0.0, 1.0);
    if shown.is_empty() || open <= 0.0 {
        return None;
    }
    let full = bounds(field, shown.len());
    let colors = &theme.settings;
    let row_y = |line: usize| full.y + PADDING + ROW * line as f32;
    let visible = highlighted
        .and_then(|at| at.checked_sub(scroll))
        .filter(|line| *line < COMBO_ROWS);
    let highlight = visible.map(|line| Panel {
        bounds: Rect {
            x: full.x + PADDING,
            y: row_y(line),
            width: full.width - PADDING * 2.0,
            height: ROW,
        },
        corner_radius: RADIUS - PADDING,
        border_width: 0.0,
        tint: colors.selection,
        border: colors.selection,
    });
    let rows = shown
        .iter()
        .skip(scroll)
        .take(COMBO_ROWS)
        .enumerate()
        .filter_map(|(line, &option)| {
            let content = options.get(option)?;
            Some(Text {
                x: full.x + PADDING + 7.0,
                center_y: row_y(line) + ROW / 2.0,
                content: (*content).to_owned(),
                size: 14.0,
                is_bold: false,
                color: if visible == Some(line) {
                    colors.row_text_selected
                } else {
                    colors.row_text
                },
                align: TextAlign::Left,
            })
        })
        .collect();
    Some(ComboList {
        panel: Panel {
            bounds: Rect {
                height: full.height * open,
                ..full
            },
            corner_radius: RADIUS,
            border_width: 1.0,
            tint: Color {
                alpha: 220,
                ..colors.window
            },
            border: colors.card_border,
        },
        highlight,
        rows,
    })
}

/// La posición dentro de las `count` opciones que hay bajo el punto.
pub fn combo_list_hit(field: Rect, count: usize, scroll: usize, x: f32, y: f32) -> Option<usize> {
    let area = bounds(field, count);
    let line = (y - area.y - PADDING) / ROW;
    let inside = x >= area.x && x < area.x + area.width && line >= 0.0;
    let at = scroll + line as usize;
    (inside && (line as usize) < COMBO_ROWS && at < count).then_some(at)
}

/// Desde qué fila enseñar para que `at` se vea.
pub fn combo_scroll(at: usize, scroll: usize, count: usize) -> usize {
    let last = count.saturating_sub(COMBO_ROWS);
    scroll
        .clamp(at.saturating_sub(COMBO_ROWS - 1), at)
        .min(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_only_as_much_as_needed() {
        assert_eq!(combo_scroll(3, 0, 12), 0);
        assert_eq!(combo_scroll(8, 0, 12), 3);
        assert_eq!(combo_scroll(1, 5, 12), 1);
    }
}

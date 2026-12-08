//! La fila del selector: nombre a la izquierda y el valor en su cápsula.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use dokka_calendar_panel::Parts;

pub const ROW_HEIGHT: f32 = 52.0;
/// Ancho aproximado de cada letra del valor y margen de la cápsula.
const PILL_ADVANCE: f32 = 7.7;
const PILL_PADDING: f32 = 24.0;
const PILL_HEIGHT: f32 = 32.0;
/// Gris translúcido de la cápsula.
const PILL_TINT: Color = Color::rgba(118, 118, 128, 31);
const CARD_RADIUS: f32 = 26.0;
const LABEL_SIZE: f32 = 16.5;
const PADDING: f32 = 16.0;

/// Tarjeta clara de la fila, o de la fila y lo que se abre debajo.
pub fn date_picker_card(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: CARD_RADIUS.min(bounds.height / 2.0),
        border_width: 1.0,
        tint: theme.settings.segment_selected,
        border: theme.settings.card_border,
    }
}

/// Cápsula del valor, a la derecha de la fila y a la medida de `value`.
pub fn date_picker_pill(row: Rect, value: &str) -> Rect {
    let width = value.chars().count() as f32 * PILL_ADVANCE + PILL_PADDING;
    Rect {
        x: row.x + row.width - PADDING - width,
        y: row.y + (row.height - PILL_HEIGHT) / 2.0,
        width,
        height: PILL_HEIGHT,
    }
}

/// Nombre de la fila y, si lleva valor, su cápsula; el valor va en azul
/// mientras `active`.
pub fn date_picker_row(
    theme: &Theme,
    row: Rect,
    label: &str,
    value: Option<&str>,
    active: bool,
) -> Parts {
    let middle = row.y + row.height / 2.0;
    let mut parts = Parts::default();
    parts.texts.push(Text {
        x: row.x + PADDING,
        center_y: middle,
        content: label.to_owned(),
        size: LABEL_SIZE,
        is_bold: false,
        color: theme.settings.row_text,
        align: TextAlign::Left,
    });
    if let Some(value) = value {
        let pill = date_picker_pill(row, value);
        let tint = PILL_TINT;
        parts.panels.push(Panel {
            bounds: pill,
            corner_radius: pill.height / 2.0,
            border_width: 0.0,
            tint,
            border: tint,
        });
        parts.texts.push(Text {
            x: pill.x + pill.width / 2.0,
            center_y: middle,
            content: value.to_owned(),
            size: LABEL_SIZE,
            is_bold: false,
            color: if active {
                theme.settings.slider_fill
            } else {
                theme.settings.row_text
            },
            align: TextAlign::Center,
        });
    }
    parts
}

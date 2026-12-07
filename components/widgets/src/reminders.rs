//! Widget de recordatorios: cuántos quedan y la lista, que se marca desde el
//! escritorio.

use crate::{WIDGET_MARGIN, WidgetLook, WidgetPalette, WidgetParts, WidgetSize, widget_palette};
use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

const ORANGE: Color = Color::rgba(255, 149, 0, 255);
const CIRCLE: f32 = 16.0;

/// Una tarea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reminder<'a> {
    /// Qué hay que hacer.
    pub title: &'a str,
    /// Recién marcada como hecha.
    pub done: bool,
}

/// Dónde empieza la lista, alto de cada fila y cuántas caben.
fn rows(bounds: Rect, size: WidgetSize) -> (f32, f32, f32, usize) {
    match size {
        WidgetSize::Small => (bounds.x + WIDGET_MARGIN, bounds.y + 90.0, 25.0, 3),
        WidgetSize::Medium => (bounds.x + 112.0, bounds.y + 31.0, 26.0, 5),
        WidgetSize::Large => (bounds.x + WIDGET_MARGIN, bounds.y + 98.0, 29.0, 9),
    }
}

/// La tarea cuya fila está en (`x`, `y`), entre las `count` que hay.
pub fn reminders_widget_hit(
    bounds: Rect,
    size: WidgetSize,
    count: usize,
    x: f32,
    y: f32,
) -> Option<usize> {
    let (left, first, height, fits) = rows(bounds, size);
    let inside = x >= left && x < bounds.x + bounds.width - 10.0;
    let row = ((y - first + height / 2.0) / height).floor();
    (inside && row >= 0.0)
        .then_some(row as usize)
        .filter(|row| *row < fits.min(count))
}

fn text(x: f32, y: f32, content: String, size: f32, is_bold: bool, color: Color) -> Text {
    Text {
        x,
        center_y: y,
        content,
        size,
        is_bold,
        color,
        align: TextAlign::Left,
    }
}

/// El círculo de una tarea: hueco, o relleno si está hecha.
fn check(palette: &WidgetPalette, accent: Color, x: f32, y: f32, done: bool) -> Vec<Panel> {
    let circle = |side: f32, tint: Color, border: Color, border_width: f32| Panel {
        bounds: Rect {
            x: x + (CIRCLE - side) / 2.0,
            y: y - side / 2.0,
            width: side,
            height: side,
        },
        corner_radius: side / 2.0,
        border_width,
        tint,
        border,
    };
    let clear = Color { alpha: 0, ..accent };
    if done {
        vec![
            circle(CIRCLE, clear, accent, 1.5),
            circle(CIRCLE - 6.0, accent, accent, 0.0),
        ]
    } else {
        vec![circle(CIRCLE, clear, palette.secondary, 1.5)]
    }
}

/// El contenido del widget. `list` es el nombre de la lista.
pub fn reminders_widget(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    list: &str,
    reminders: &[Reminder<'_>],
) -> WidgetParts {
    let palette = widget_palette(look);
    let accent = if palette.colorful {
        ORANGE
    } else {
        palette.primary
    };
    let mut parts = WidgetParts::default();
    let left = bounds.x + WIDGET_MARGIN;
    let pending = reminders.iter().filter(|reminder| !reminder.done).count();
    let count = pending.to_string();
    parts.texts.push(text(
        left,
        bounds.y + 33.0,
        count,
        32.0,
        true,
        palette.primary,
    ));
    parts.texts.push(text(
        left,
        bounds.y + 59.0,
        list.to_owned(),
        13.0,
        true,
        accent,
    ));
    let (x, first, height, fits) = rows(bounds, size);
    if reminders.is_empty() {
        let note = "Todo hecho".to_owned();
        parts
            .texts
            .push(text(x, first, note, 13.0, false, palette.secondary));
    }
    for (index, reminder) in reminders.iter().take(fits).enumerate() {
        let y = first + index as f32 * height;
        parts
            .panels
            .extend(check(&palette, accent, x, y, reminder.done));
        let color = if reminder.done {
            palette.secondary
        } else {
            palette.primary
        };
        let title = reminder.title.to_owned();
        parts
            .texts
            .push(text(x + CIRCLE + 8.0, y, title, 13.0, false, color));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_row_hits_its_reminder() {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 164.0,
            height: 164.0,
        };
        let hit = |y| reminders_widget_hit(bounds, WidgetSize::Small, 5, 40.0, y);
        assert_eq!(hit(90.0), Some(0));
        assert_eq!(hit(140.0), Some(2));
        assert_eq!(hit(60.0), None);
        // La cuarta no cabe en el pequeño.
        assert_eq!(hit(165.0), None);
    }
}

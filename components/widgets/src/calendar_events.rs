//! Las piezas comunes: la fecha y la caja de un evento.

use crate::{WidgetPalette, WidgetParts};
use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

use crate::calendar_props::{CalendarEvent, CalendarWidgetProps};

pub(crate) const RED: Color = Color::rgba(251, 60, 66, 255);
const MAGENTA: Color = Color::rgba(222, 22, 228, 255);
const MAGENTA_SOFT: Color = Color::rgba(244, 218, 244, 255);
const MAGENTA_TITLE: Color = Color::rgba(112, 12, 112, 255);
const MAGENTA_TEXT: Color = Color::rgba(166, 16, 174, 255);

// Los mismos, sobre fondo oscuro.
const MAGENTA_DEEP: Color = Color::rgba(70, 22, 74, 255);
const MAGENTA_BRIGHT: Color = Color::rgba(247, 196, 250, 255);
const MAGENTA_LIGHT: Color = Color::rgba(228, 120, 234, 255);

pub(crate) const HEADER_SIZE: f32 = 11.0;
const DAY_SIZE: f32 = 37.0;
const TEXT_SIZE: f32 = 11.0;
pub(crate) const LINE: f32 = 12.0;
const EVENT_RADIUS: f32 = 5.0;

pub(crate) fn text(x: f32, y: f32, content: String, size: f32, color: Color) -> Text {
    Text {
        x,
        center_y: y,
        content,
        size,
        is_bold: false,
        color,
        align: TextAlign::Left,
    }
}

/// Encabezado en mayúsculas y negrita.
pub(crate) fn header(x: f32, y: f32, content: &str, color: Color) -> Text {
    Text {
        is_bold: true,
        ..text(x, y, content.to_uppercase(), HEADER_SIZE, color)
    }
}

pub(crate) fn flat(bounds: Rect, radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

/// El día de la semana y el número, arriba a la izquierda desde (`x`, `top`).
pub(crate) fn date(
    palette: &WidgetPalette,
    x: f32,
    top: f32,
    props: &CalendarWidgetProps<'_>,
    parts: &mut WidgetParts,
) {
    let accent = if palette.colorful {
        RED
    } else {
        palette.primary
    };
    parts
        .texts
        .push(header(x, top + 24.5, props.weekday, accent));
    let day = props.day.to_string();
    parts
        .texts
        .push(text(x, top + 49.0, day, DAY_SIZE, palette.primary));
}

/// Hora como en un reloj de 12: `4:00`.
fn clock((hour, minute): (u16, u16)) -> String {
    format!("{}:{minute:02}", (hour + 11) % 12 + 1)
}

fn half((hour, _): (u16, u16)) -> &'static str {
    if hour < 12 { "AM" } else { "PM" }
}

pub(crate) fn time_range(event: &CalendarEvent<'_>) -> String {
    let (from, to) = (clock(event.start), clock(event.end));
    format!("{from}–{to} {}", half(event.end))
}

pub(crate) fn start_time(event: &CalendarEvent<'_>) -> String {
    format!("{} {}", clock(event.start), half(event.start))
}

/// Alto de la caja con esas líneas.
pub(crate) fn event_height(lines: usize) -> f32 {
    lines as f32 * LINE + 4.0
}

/// Caja de un evento: la franja de su calendario y sus líneas. La primera es el
/// título.
pub(crate) fn event_box(
    palette: &WidgetPalette,
    bounds: Rect,
    lines: Vec<String>,
    parts: &mut WidgetParts,
) {
    let dark = palette.background.red < 128;
    let (fill, bar, title, rest) = if palette.colorful && dark {
        (MAGENTA_DEEP, MAGENTA, MAGENTA_BRIGHT, MAGENTA_LIGHT)
    } else if palette.colorful {
        (MAGENTA_SOFT, MAGENTA, MAGENTA_TITLE, MAGENTA_TEXT)
    } else {
        let fill = Color {
            alpha: 48,
            ..palette.primary
        };
        (fill, palette.primary, palette.primary, palette.secondary)
    };
    parts.panels.push(flat(bounds, EVENT_RADIUS, fill));
    let stripe = Rect {
        x: bounds.x + 3.0,
        y: bounds.y + 3.0,
        width: 2.5,
        height: bounds.height - 6.0,
    };
    parts.panels.push(flat(stripe, 1.25, bar));
    for (index, line) in lines.into_iter().enumerate() {
        let color = if index == 0 { title } else { rest };
        let y = bounds.y + 8.0 + index as f32 * LINE;
        parts
            .texts
            .push(text(bounds.x + 9.0, y, line, TEXT_SIZE, color));
    }
}

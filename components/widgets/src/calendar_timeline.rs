//! Tamaño grande: la agenda de hoy y de mañana por horas.

use crate::{WIDGET_MARGIN, WidgetPalette, WidgetParts};
use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

use crate::calendar_events::{HEADER_SIZE, LINE, RED, date, event_box, flat, header, start_time};
use crate::calendar_props::{CalendarEvent, CalendarWidgetProps};

/// Hueco a la izquierda de cada columna para el número de la hora.
const LABEL: f32 = 10.0;
const COLUMN: f32 = 150.0;
/// Dónde empieza la columna de mañana.
const RIGHT: f32 = 176.0;
/// Primera hora de mañana.
const MORNING: u16 = 7;

struct Column {
    x: f32,
    /// Altura de la primera línea.
    top: f32,
    /// Alto de una hora.
    hour: f32,
    first: u16,
    hours: u16,
}

impl Column {
    /// Altura de un momento del día, o `None` si no se ve.
    fn at(&self, (hour, minute): (u16, u16)) -> Option<f32> {
        let passed = f32::from(hour) - f32::from(self.first) + f32::from(minute) / 60.0;
        let last = f32::from(self.hours.saturating_sub(1));
        (0.0..=last)
            .contains(&passed)
            .then_some(self.top + passed * self.hour)
    }

    fn line(&self, y: f32, color: Color) -> Panel {
        let bounds = Rect {
            x: self.x + LABEL,
            y: y - 0.5,
            width: COLUMN - LABEL,
            height: 1.0,
        };
        flat(bounds, 0.0, color)
    }

    fn grid(&self, palette: &WidgetPalette, parts: &mut WidgetParts) {
        for index in 0..self.hours {
            let y = self.top + f32::from(index) * self.hour;
            parts.panels.push(self.line(y, palette.line));
            parts.texts.push(Text {
                x: self.x + LABEL - 3.5,
                center_y: y,
                content: ((self.first + index + 11) % 12 + 1).to_string(),
                size: HEADER_SIZE,
                is_bold: true,
                color: palette.secondary,
                align: TextAlign::Right,
            });
        }
    }

    fn events(
        &self,
        palette: &WidgetPalette,
        events: &[CalendarEvent<'_>],
        parts: &mut WidgetParts,
    ) {
        for event in events {
            let Some(top) = self.at(event.start) else {
                continue;
            };
            let bottom = self.at(event.end).unwrap_or(top + self.hour);
            let bounds = Rect {
                x: self.x + LABEL,
                y: top + 1.0,
                width: COLUMN - LABEL,
                height: (bottom - top - 2.0).max(LINE),
            };
            let mut lines = vec![event.title.to_owned()];
            // La hora y el lugar solo si la caja es alta.
            if bounds.height > LINE * 3.0 {
                lines.push(start_time(event));
                lines.push(event.place.to_owned());
            }
            event_box(palette, bounds, lines, parts);
        }
    }
}

pub(crate) fn large(
    palette: &WidgetPalette,
    bounds: Rect,
    props: &CalendarWidgetProps<'_>,
    parts: &mut WidgetParts,
) {
    let left = bounds.x + WIDGET_MARGIN;
    date(palette, left, bounds.y, props, parts);
    let (x, y) = (bounds.x + RIGHT + LABEL, bounds.y + 24.5);
    parts.texts.push(header(x, y, "Mañana", palette.secondary));
    // Hoy empieza en la hora actual.
    let today = Column {
        x: left,
        top: bounds.y + 86.0,
        hour: 58.0,
        first: props.now.0.min(19),
        hours: 5,
    };
    let tomorrow = Column {
        x: bounds.x + RIGHT,
        top: bounds.y + 49.5,
        hour: 38.25,
        first: MORNING,
        hours: 8,
    };
    today.grid(palette, parts);
    tomorrow.grid(palette, parts);
    today.events(palette, props.today, parts);
    tomorrow.events(palette, props.tomorrow, parts);
    if let Some(y) = today.at(props.now) {
        let color = if palette.colorful {
            RED
        } else {
            palette.primary
        };
        parts.panels.push(today.line(y, color));
        let dot = Rect {
            x: today.x + LABEL - 4.0,
            y: y - 4.0,
            width: 8.0,
            height: 8.0,
        };
        parts.panels.push(flat(dot, 4.0, color));
    }
}

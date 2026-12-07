//! Tamaños pequeño y mediano: la fecha y los siguientes eventos.

use crate::{WIDGET_MARGIN, WidgetPalette, WidgetParts};
use dokka_scene::Rect;

use crate::calendar_events::{date, event_box, event_height, header, time_range};
use crate::calendar_props::{CalendarEvent, CalendarWidgetProps};

const TIMED_TOP: f32 = 72.0;
const GAP: f32 = 4.0;
/// Separación entre las dos columnas del mediano.
const COLUMNS: f32 = 16.0;

/// Pinta un evento y devuelve su alto.
fn boxed(
    palette: &WidgetPalette,
    (x, y, width): (f32, f32, f32),
    event: &CalendarEvent<'_>,
    with_place: bool,
    parts: &mut WidgetParts,
) -> f32 {
    let mut lines = vec![event.title.to_owned()];
    if with_place && !event.place.is_empty() {
        lines.push(event.place.to_owned());
    }
    lines.push(time_range(event));
    let height = event_height(lines.len());
    let bounds = Rect {
        x,
        y,
        width,
        height,
    };
    event_box(palette, bounds, lines, parts);
    height
}

pub(crate) fn small(
    palette: &WidgetPalette,
    bounds: Rect,
    props: &CalendarWidgetProps<'_>,
    parts: &mut WidgetParts,
) {
    let x = bounds.x + WIDGET_MARGIN;
    let width = bounds.width - WIDGET_MARGIN * 2.0;
    date(palette, x, bounds.y, props, parts);
    let mut y = bounds.y + TIMED_TOP;
    // El primero lleva el lugar; el segundo, solo la hora.
    for (index, event) in props.today.iter().take(2).enumerate() {
        y += boxed(palette, (x, y, width), event, index == 0, parts) + GAP;
    }
}

pub(crate) fn medium(
    palette: &WidgetPalette,
    bounds: Rect,
    props: &CalendarWidgetProps<'_>,
    parts: &mut WidgetParts,
) {
    let x = bounds.x + WIDGET_MARGIN;
    let width = (bounds.width - WIDGET_MARGIN * 2.0 - COLUMNS) / 2.0;
    date(palette, x, bounds.y, props, parts);
    if let Some(event) = props.today.first() {
        boxed(
            palette,
            (x, bounds.y + TIMED_TOP, width),
            event,
            true,
            parts,
        );
    }
    let right = x + width + COLUMNS;
    let mut y = bounds.y + WIDGET_MARGIN;
    if let Some(event) = props.today.get(1) {
        y += boxed(palette, (right, y, width), event, true, parts) + GAP;
    }
    if let Some(event) = props.tomorrow.first() {
        let title = header(right, y + 10.0, "Mañana", palette.secondary);
        parts.texts.push(title);
        boxed(palette, (right, y + 21.0, width), event, true, parts);
    }
}

//! Eventos de muestra, con la fecha de hoy.

use dokka_scene::Rect;
use dokka_widgets::{CalendarEvent, CalendarWidgetProps, calendar_widget};
use dokka_widgets::{WidgetLook, WidgetParts, WidgetSize};

const WEEKDAYS: [&str; 7] = [
    "Domingo",
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
];

const fn event(
    title: &'static str,
    place: &'static str,
    start: (u16, u16),
    end: (u16, u16),
) -> CalendarEvent<'static> {
    CalendarEvent {
        title,
        place,
        start,
        end,
    }
}

const TODAY: [CalendarEvent<'static>; 2] = [
    event("Clase de yoga", "Parque Central", (16, 0), (17, 0)),
    event("Cena con Ana", "La Terraza", (18, 0), (19, 30)),
];
const TOMORROW: [CalendarEvent<'static>; 1] =
    [event("Recoger el café", "Cafetería", (8, 30), (9, 0))];

pub(crate) fn calendar(look: &WidgetLook, bounds: Rect, size: WidgetSize) -> WidgetParts {
    let date = js_sys::Date::new_0();
    let props = CalendarWidgetProps {
        weekday: WEEKDAYS[date.get_day() as usize % 7],
        day: date.get_date() as u16,
        today: &TODAY,
        tomorrow: &TOMORROW,
        // Hora fija para que la agenda enseñe los eventos de muestra.
        now: (13, 15),
    };
    calendar_widget(look, bounds, size, &props)
}

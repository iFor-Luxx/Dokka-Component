//! La hora real en cuatro ciudades.

use dokka_scene::Rect;
use dokka_widgets::{ClockCity, ClockTime, clock_widget};
use dokka_widgets::{WidgetLook, WidgetParts, WidgetSize};

/// Ciudades y sus horas respecto a UTC, en horario de invierno.
const CITIES: [(&str, i32); 4] = [("Bogotá", -5), ("Londres", 0), ("Madrid", 1), ("Tokio", 9)];

fn time_at(date: &js_sys::Date, hours: i32) -> ClockTime {
    let second = date.get_utc_seconds() as f32 + date.get_utc_milliseconds() as f32 / 1000.0;
    ClockTime {
        hour: (date.get_utc_hours() as i32 + hours).rem_euclid(24) as u16,
        minute: date.get_utc_minutes() as u16,
        second,
    }
}

pub(crate) fn clock(look: &WidgetLook, bounds: Rect, size: WidgetSize) -> WidgetParts {
    let date = js_sys::Date::new_0();
    let local = -(date.get_timezone_offset() as i32) / 60;
    // El pequeño muestra la hora local.
    if size == WidgetSize::Small {
        let here = ClockCity {
            name: "",
            offset: "",
            time: time_at(&date, local),
        };
        return clock_widget(look, bounds, size, &[here]);
    }
    let offsets = CITIES.map(|(_, hours)| match hours - local {
        0 => "Hoy".to_owned(),
        apart => format!("{apart:+} h"),
    });
    let cities: Vec<ClockCity<'_>> = CITIES
        .into_iter()
        .zip(&offsets)
        .map(|((name, hours), offset)| ClockCity {
            name,
            offset,
            time: time_at(&date, hours),
        })
        .collect();
    clock_widget(look, bounds, size, &cities)
}

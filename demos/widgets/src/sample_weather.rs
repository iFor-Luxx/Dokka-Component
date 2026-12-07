//! Un tiempo de muestra.

use dokka_scene::Rect;
use dokka_widgets::{DayForecast, HourForecast, Sky, WeatherWidgetProps, weather_widget};
use dokka_widgets::{WidgetLook, WidgetParts, WidgetSize};

pub(crate) fn weather(look: &WidgetLook, bounds: Rect, size: WidgetSize) -> WidgetParts {
    let hours = [
        ("14 h", Sky::Sunny, 21),
        ("15 h", Sky::Sunny, 22),
        ("16 h", Sky::PartlyCloudy, 21),
        ("17 h", Sky::Cloudy, 19),
        ("18 h", Sky::Rain, 17),
        ("19 h", Sky::Rain, 16),
    ]
    .map(|(label, sky, temperature)| HourForecast {
        label,
        sky,
        temperature,
    });
    let days = [
        ("Mar", Sky::PartlyCloudy, 11, 21),
        ("Mié", Sky::Rain, 10, 17),
        ("Jue", Sky::Cloudy, 9, 18),
        ("Vie", Sky::Sunny, 12, 23),
        ("Sáb", Sky::Sunny, 13, 24),
    ]
    .map(|(label, sky, low, high)| DayForecast {
        label,
        sky,
        low,
        high,
    });
    let props = WeatherWidgetProps {
        city: "Bogotá",
        temperature: 20,
        sky: Sky::PartlyCloudy,
        summary: "Parcialmente nublado",
        high: 22,
        low: 11,
        hours: &hours,
        days: &days,
    };
    weather_widget(look, bounds, size, &props)
}

use std::sync::Arc;

use crate::{WIDGET_MARGIN, WIDGET_RADIUS, WidgetLook, WidgetParts, WidgetSize, widget_palette};
use dokka_scene::{Color, Icon, IconImage, Panel, Rect, Text, TextAlign};

use crate::weather_sky::{Sky, drawing};

const DAY_SKY: Color = Color::rgba(62, 132, 214, 255);
const NIGHT_SKY: Color = Color::rgba(24, 38, 78, 255);
const SUN: Color = Color::rgba(255, 208, 60, 255);
const WATER: Color = Color::rgba(130, 205, 255, 255);
const WARM: Color = Color::rgba(255, 180, 52, 255);
const WHITE: Color = Color::rgba(255, 255, 255, 255);

/// El tiempo a una hora.
#[derive(Debug, Clone, Copy)]
pub struct HourForecast<'a> {
    /// Como "14 h".
    pub label: &'a str,
    /// Cielo.
    pub sky: Sky,
    /// Grados.
    pub temperature: i16,
}

/// El tiempo de un día.
#[derive(Debug, Clone, Copy)]
pub struct DayForecast<'a> {
    /// Como "Mar".
    pub label: &'a str,
    /// Cielo.
    pub sky: Sky,
    /// Mínima.
    pub low: i16,
    /// Máxima.
    pub high: i16,
}

/// Lo que muestra el widget.
#[derive(Debug, Clone, Copy)]
pub struct WeatherWidgetProps<'a> {
    /// Lugar.
    pub city: &'a str,
    /// Grados ahora.
    pub temperature: i16,
    /// Cielo ahora.
    pub sky: Sky,
    /// El cielo en palabras.
    pub summary: &'a str,
    /// Máxima de hoy.
    pub high: i16,
    /// Mínima de hoy.
    pub low: i16,
    /// Próximas horas; caben seis.
    pub hours: &'a [HourForecast<'a>],
    /// Próximos días; caben cinco.
    pub days: &'a [DayForecast<'a>],
}

/// Pincel común: dónde y con qué colores.
struct Ink {
    primary: Color,
    secondary: Color,
    line: Color,
    sky: [Color; 3],
    bar: Color,
}

fn text(x: f32, y: f32, content: String, size: f32, color: Color, align: TextAlign) -> Text {
    Text {
        x,
        center_y: y,
        content,
        size,
        is_bold: false,
        color,
        align,
    }
}

fn bold(text: Text) -> Text {
    Text {
        is_bold: true,
        ..text
    }
}

fn flat(bounds: Rect, radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

fn picture(ink: &Ink, sky: Sky, (x, y): (f32, f32), side: f32) -> Icon {
    Icon {
        x: x - side / 2.0,
        y: y - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing(sky, ink.sky)))),
        placeholder: ink.line,
        placeholder_radius: side / 2.0,
    }
}

/// Ciudad y temperatura, arriba a la izquierda.
fn now(ink: &Ink, bounds: Rect, props: &WeatherWidgetProps<'_>, parts: &mut WidgetParts) {
    let x = bounds.x + WIDGET_MARGIN;
    parts.texts.push(bold(text(
        x,
        bounds.y + 24.0,
        props.city.to_owned(),
        13.0,
        ink.primary,
        TextAlign::Left,
    )));
    let degrees = format!("{}°", props.temperature);
    parts.texts.push(text(
        x,
        bounds.y + 55.0,
        degrees,
        40.0,
        ink.primary,
        TextAlign::Left,
    ));
}

fn range(props: &WeatherWidgetProps<'_>) -> String {
    format!("Máx {}°  Mín {}°", props.high, props.low)
}

fn hours(ink: &Ink, bounds: Rect, top: f32, list: &[HourForecast<'_>], parts: &mut WidgetParts) {
    let cell = (bounds.width - WIDGET_MARGIN * 2.0) / 6.0;
    for (index, hour) in list.iter().take(6).enumerate() {
        let x = bounds.x + WIDGET_MARGIN + (index as f32 + 0.5) * cell;
        let y = bounds.y + top;
        let label = hour.label.to_owned();
        let degrees = format!("{}°", hour.temperature);
        let center = TextAlign::Center;
        parts
            .texts
            .push(text(x, y, label, 11.0, ink.secondary, center));
        parts
            .icons
            .push(picture(ink, hour.sky, (x, y + 22.0), 22.0));
        parts
            .texts
            .push(text(x, y + 45.0, degrees, 13.0, ink.primary, center));
    }
}

/// Una fila por día, con la barra de su mínima a su máxima dentro de la semana.
fn days(ink: &Ink, bounds: Rect, list: &[DayForecast<'_>], parts: &mut WidgetParts) {
    let list = &list[..list.len().min(5)];
    let coldest = list.iter().map(|day| day.low).min().unwrap_or(0);
    let hottest = list.iter().map(|day| day.high).max().unwrap_or(1);
    let span = f32::from((hottest - coldest).max(1));
    let (left, right) = (
        bounds.x + WIDGET_MARGIN,
        bounds.x + bounds.width - WIDGET_MARGIN,
    );
    let (from, wide) = (left + 128.0, right - left - 128.0 - 38.0);
    for (index, day) in list.iter().enumerate() {
        let y = bounds.y + 180.0 + index as f32 * 31.0;
        let label = day.label.to_owned();
        parts.texts.push(bold(text(
            left,
            y,
            label,
            12.0,
            ink.primary,
            TextAlign::Left,
        )));
        parts
            .icons
            .push(picture(ink, day.sky, (left + 60.0, y), 20.0));
        parts.texts.push(text(
            from - 10.0,
            y,
            format!("{}°", day.low),
            12.0,
            ink.secondary,
            TextAlign::Right,
        ));
        let track = Rect {
            x: from,
            y: y - 2.5,
            width: wide,
            height: 5.0,
        };
        parts.panels.push(flat(track, 2.5, ink.line));
        let start = f32::from(day.low - coldest) / span;
        let end = f32::from(day.high - coldest) / span;
        let fill = Rect {
            x: from + wide * start,
            width: (wide * (end - start)).max(5.0),
            ..track
        };
        parts.panels.push(flat(fill, 2.5, ink.bar));
        parts.texts.push(text(
            right,
            y,
            format!("{}°", day.high),
            12.0,
            ink.primary,
            TextAlign::Right,
        ));
    }
}

/// El contenido del widget dentro de `bounds`.
pub fn weather_widget(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    props: &WeatherWidgetProps<'_>,
) -> WidgetParts {
    let palette = widget_palette(look);
    let mut parts = WidgetParts::default();
    let ink = if palette.colorful {
        // A todo color el fondo es el cielo.
        let sky = if look.dark { NIGHT_SKY } else { DAY_SKY };
        parts.panels.push(flat(bounds, WIDGET_RADIUS, sky));
        let soft = Color {
            alpha: 190,
            ..WHITE
        };
        Ink {
            primary: WHITE,
            secondary: soft,
            line: Color { alpha: 60, ..WHITE },
            sky: [SUN, WHITE, WATER],
            bar: WARM,
        }
    } else {
        Ink {
            primary: palette.primary,
            secondary: palette.secondary,
            line: palette.line,
            sky: [palette.primary, palette.primary, palette.secondary],
            bar: palette.primary,
        }
    };
    now(&ink, bounds, props, &mut parts);
    let left = bounds.x + WIDGET_MARGIN;
    let right = bounds.x + bounds.width - WIDGET_MARGIN;
    if size == WidgetSize::Small {
        let at = (left + 12.0, bounds.y + 100.0);
        parts.icons.push(picture(&ink, props.sky, at, 24.0));
        for (y, content) in [(122.0, props.summary.to_owned()), (138.0, range(props))] {
            parts.texts.push(text(
                left,
                bounds.y + y,
                content,
                12.0,
                ink.primary,
                TextAlign::Left,
            ));
        }
        return parts;
    }
    let at = (right - 12.0, bounds.y + 24.0);
    parts.icons.push(picture(&ink, props.sky, at, 24.0));
    for (y, content) in [(48.0, props.summary.to_owned()), (65.0, range(props))] {
        parts.texts.push(text(
            right,
            bounds.y + y,
            content,
            12.0,
            ink.primary,
            TextAlign::Right,
        ));
    }
    hours(&ink, bounds, 96.0, props.hours, &mut parts);
    if size == WidgetSize::Large {
        let line = Rect {
            x: left,
            y: bounds.y + 157.0,
            width: right - left,
            height: 1.0,
        };
        parts.panels.push(flat(line, 0.0, ink.line));
        days(&ink, bounds, props.days, &mut parts);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_large_size_shows_days() {
        let day = DayForecast {
            label: "Mar",
            sky: Sky::Rain,
            low: 10,
            high: 20,
        };
        let props = WeatherWidgetProps {
            city: "Bogotá",
            temperature: 18,
            sky: Sky::Sunny,
            summary: "Despejado",
            high: 21,
            low: 9,
            hours: &[],
            days: &[day],
        };
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 344.0,
            height: 344.0,
        };
        let icons = |size| {
            let look = WidgetLook::default();
            weather_widget(&look, bounds, size, &props).icons.len()
        };
        assert_eq!(icons(WidgetSize::Large), icons(WidgetSize::Medium) + 1);
    }
}

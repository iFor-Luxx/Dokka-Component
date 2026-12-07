use std::sync::Arc;

use crate::{WidgetLook, WidgetPalette, WidgetParts, WidgetSize, widget_palette};
use dokka_scene::{Color, Icon, IconImage, Rect, Text, TextAlign};

use crate::clock_face::{ClockTime, Dial, face};

const ORANGE: Color = Color::rgba(255, 149, 0, 255);
/// Aire alrededor de la esfera del tamaño pequeño.
const SINGLE_MARGIN: f32 = 11.0;

/// Una ciudad y la hora que es en ella.
#[derive(Debug, Clone, Copy)]
pub struct ClockCity<'a> {
    /// Nombre.
    pub name: &'a str,
    /// Diferencia con la hora local, como "+6 h".
    pub offset: &'a str,
    /// Su hora.
    pub time: ClockTime,
}

fn dial(palette: &WidgetPalette, night: bool) -> Dial {
    if !palette.colorful {
        let face = Color {
            alpha: if night { 22 } else { 56 },
            ..palette.primary
        };
        return Dial {
            face,
            ink: palette.primary,
            mark: palette.secondary,
            second: palette.primary,
        };
    }
    let (face, ink, mark) = if night {
        (
            Color::rgba(44, 44, 46, 255),
            Color::rgba(255, 255, 255, 255),
            Color::rgba(142, 142, 147, 255),
        )
    } else {
        (
            Color::rgba(255, 255, 255, 255),
            Color::rgba(0, 0, 0, 255),
            Color::rgba(174, 174, 178, 255),
        )
    };
    Dial {
        face,
        ink,
        mark,
        second: ORANGE,
    }
}

fn clock((x, y, side): (f32, f32, f32), dial: Dial, time: ClockTime, numbers: bool) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(face(dial, time, numbers)))),
        placeholder: dial.face,
        placeholder_radius: side / 2.0,
    }
}

fn caption(x: f32, y: f32, content: &str, size: f32, color: Color) -> Text {
    Text {
        x,
        center_y: y,
        content: content.to_owned(),
        size,
        is_bold: false,
        color,
        align: TextAlign::Center,
    }
}

/// El contenido del widget dentro de `bounds`. El pequeño usa la primera
/// ciudad; el mediano y el grande, hasta cuatro.
pub fn clock_widget(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    cities: &[ClockCity<'_>],
) -> WidgetParts {
    let palette = widget_palette(look);
    let mut parts = WidgetParts::default();
    let (columns, rows, side, top) = match size {
        WidgetSize::Small => {
            if let Some(city) = cities.first() {
                let side = bounds.width.min(bounds.height) - SINGLE_MARGIN * 2.0;
                let area = (bounds.x + SINGLE_MARGIN, bounds.y + SINGLE_MARGIN, side);
                // Una sola esfera sigue el modo claro u oscuro, no la hora.
                let dial = dial(&palette, look.dark);
                parts.icons.push(clock(area, dial, city.time, true));
            }
            return parts;
        }
        WidgetSize::Medium => (4, 1, 68.0, 28.0),
        WidgetSize::Large => (2, 2, 108.0, 14.0),
    };
    let cell = (bounds.width - 24.0) / columns as f32;
    let row = bounds.height / rows as f32;
    for (index, city) in cities.iter().take(4).enumerate() {
        let upper = bounds.y + (index / columns) as f32 * row + top;
        let middle = bounds.x + 12.0 + ((index % columns) as f32 + 0.5) * cell;
        let night = !(6..18).contains(&city.time.hour);
        let area = (middle - side / 2.0, upper, side);
        let numbers = size == WidgetSize::Large;
        parts
            .icons
            .push(clock(area, dial(&palette, night), city.time, numbers));
        let name = upper + side + 14.0;
        parts
            .texts
            .push(caption(middle, name, city.name, 12.0, palette.primary));
        let offset = caption(middle, name + 15.0, city.offset, 11.0, palette.secondary);
        parts.texts.push(offset);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medium_and_large_show_up_to_four_cities() {
        let city = ClockCity {
            name: "Madrid",
            offset: "+6 h",
            time: ClockTime::default(),
        };
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 344.0,
            height: 344.0,
        };
        let look = WidgetLook::default();
        let cities = [city; 6];
        for (size, clocks) in [
            (WidgetSize::Small, 1),
            (WidgetSize::Medium, 4),
            (WidgetSize::Large, 4),
        ] {
            let parts = clock_widget(&look, bounds, size, &cities);
            assert_eq!(parts.icons.len(), clocks);
        }
    }
}

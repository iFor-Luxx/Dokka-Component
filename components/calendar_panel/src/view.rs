//! El panel que se abre desde el reloj: la tarjeta y el calendario.

use dokka_nav_pill::NavPillIcons;
use dokka_scene::{Panel, Rect, Size};
use dokka_theme::Theme;

use crate::calendar::{CALENDAR_WIDTH, CalendarProps, calendar, calendar_height};
use crate::parts::Parts;

/// Esquinas de la tarjeta.
const RADIUS: f32 = 26.0;

/// El panel entero: la tarjeta y, encima, el calendario.
#[derive(Debug, Clone)]
pub struct CalendarPanel {
    pub card: Panel,
    pub parts: Parts,
}

/// Tamaño del panel: crece con las semanas del mes.
pub fn calendar_panel_size(props: &CalendarProps<'_>) -> Size {
    Size {
        width: CALENDAR_WIDTH,
        height: calendar_height(props),
    }
}

/// El panel con su esquina en (`x`, `y`).
pub fn calendar_panel(
    theme: &Theme,
    drawings: &NavPillIcons,
    x: f32,
    y: f32,
    props: &CalendarProps<'_>,
) -> CalendarPanel {
    let size = calendar_panel_size(props);
    CalendarPanel {
        card: Panel {
            bounds: Rect {
                x,
                y,
                width: size.width,
                height: size.height,
            },
            corner_radius: RADIUS,
            border_width: 1.0,
            tint: theme.settings.segment_selected,
            border: theme.settings.card_border,
        },
        parts: calendar(theme, drawings, x, y, props),
    }
}

//! La píldora de mes: dónde está y qué mitad hay bajo el cursor.

use dokka_nav_pill::{NavHalf, NavPillProps, nav_pill_at};
use dokka_scene::Rect;
use dokka_theme::popup as measures;

use crate::calendar::{CALENDAR_WIDTH, TITLE_Y};

/// Cápsula de navegación, a la derecha del título, para el calendario con su
/// esquina en (`x`, `y`). Queda a la misma distancia del borde de arriba que
/// del derecho, para que su curva sea concéntrica con la de la tarjeta.
pub fn calendar_nav_pill(x: f32, y: f32) -> Rect {
    let margin = TITLE_Y - measures::CALENDAR_NAV_PILL_HEIGHT / 2.0;
    Rect {
        x: x + CALENDAR_WIDTH - margin - measures::CALENDAR_NAV_PILL_WIDTH,
        y: y + margin,
        width: measures::CALENDAR_NAV_PILL_WIDTH,
        height: measures::CALENDAR_NAV_PILL_HEIGHT,
    }
}

/// Píldora del calendario, con ambas mitades disponibles.
pub fn calendar_pill_props(x: f32, y: f32, hovered: Option<NavHalf>) -> NavPillProps {
    NavPillProps {
        bounds: calendar_nav_pill(x, y),
        can_previous: true,
        can_next: true,
        hovered,
        liquid: Default::default(),
    }
}

/// Mitad de la píldora bajo el punto (`px`, `py`).
pub fn calendar_hovered(x: f32, y: f32, px: f32, py: f32) -> Option<NavHalf> {
    nav_pill_at(&calendar_pill_props(x, y, None), px, py)
}

/// Paso de mes si el punto (`px`, `py`) cae en la píldora del calendario con
/// su esquina en (`x`, `y`): el nuevo desfase respecto al mes actual.
pub fn calendar_step(offset: i32, x: f32, y: f32, px: f32, py: f32) -> Option<i32> {
    match calendar_hovered(x, y, px, py)? {
        NavHalf::Previous => Some(offset - 1),
        NavHalf::Next => Some(offset + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CalendarHit, CalendarProps, Liquid, calendar_hit};

    #[test]
    fn each_half_of_the_pill_turns_the_month() {
        let props = CalendarProps {
            shown: (2026, 12),
            selected: (2026, 12, 8),
            today: (2026, 12, 8),
            monday_first: true,
            wheels: None,
            opacity: 1.0,
            hovered: None,
            liquid: Liquid::default(),
            slide: None,
        };
        let pill = calendar_nav_pill(0.0, 0.0);
        // El mismo margen arriba que a la derecha.
        assert_eq!(CALENDAR_WIDTH - (pill.x + pill.width), pill.y);
        let y = pill.y + pill.height / 2.0;
        let left = calendar_hit(0.0, 0.0, &props, pill.x + 2.0, y);
        let right = calendar_hit(0.0, 0.0, &props, pill.x + pill.width - 2.0, y);
        assert_eq!(left, Some(CalendarHit::Previous));
        assert_eq!(right, Some(CalendarHit::Next));
        assert_eq!(calendar_step(0, 0.0, 0.0, pill.x + 2.0, y), Some(-1));
        assert_eq!(
            calendar_step(0, 0.0, 0.0, pill.x + pill.width - 2.0, y),
            Some(1)
        );
    }
}

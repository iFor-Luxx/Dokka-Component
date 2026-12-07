//! Widget de calendario: la fecha de hoy y los eventos. En pequeño, los dos
//! siguientes; en mediano, también los de mañana; en grande, la agenda por horas.

use dokka_scene::Rect;

use crate::calendar_props::CalendarWidgetProps;
use crate::{WidgetLook, WidgetParts, WidgetSize, widget_palette};
use crate::{calendar_agenda, calendar_timeline};

/// El contenido del widget dentro de `bounds`, que mide lo que
/// `widget_size(size)`.
pub fn calendar_widget(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    props: &CalendarWidgetProps<'_>,
) -> WidgetParts {
    let palette = widget_palette(look);
    let mut parts = WidgetParts::default();
    match size {
        WidgetSize::Small => calendar_agenda::small(&palette, bounds, props, &mut parts),
        WidgetSize::Medium => calendar_agenda::medium(&palette, bounds, props, &mut parts),
        WidgetSize::Large => calendar_timeline::large(&palette, bounds, props, &mut parts),
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar_props::CalendarEvent;
    use crate::widget_size;

    #[test]
    fn everything_stays_inside_the_card() {
        let event = CalendarEvent {
            title: "Reunión",
            place: "Sala 2",
            start: (16, 0),
            end: (17, 0),
        };
        let events = [event; 3];
        let props = CalendarWidgetProps {
            weekday: "Lunes",
            day: 7,
            today: &events,
            tomorrow: &events,
            now: (13, 20),
        };
        for size in [WidgetSize::Small, WidgetSize::Medium, WidgetSize::Large] {
            let measures = widget_size(size);
            let bounds = Rect {
                x: 0.0,
                y: 0.0,
                width: measures.width,
                height: measures.height,
            };
            let parts = calendar_widget(&WidgetLook::default(), bounds, size, &props);
            assert!(parts.panels.iter().all(|panel| {
                let area = panel.bounds;
                area.x >= 0.0
                    && area.y >= 0.0
                    && area.x + area.width <= bounds.width
                    && area.y + area.height <= bounds.height
            }));
        }
    }
}

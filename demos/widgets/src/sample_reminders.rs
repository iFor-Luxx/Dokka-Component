//! Una lista de muestra.

use dokka_scene::Rect;
use dokka_widgets::{Reminder, reminders_widget};
use dokka_widgets::{WidgetLook, WidgetParts, WidgetSize};

pub(crate) const TASKS: [&str; 9] = [
    "Comprar pan",
    "Llamar a Ana",
    "Regar plantas",
    "Pagar la luz",
    "Enviar informe",
    "Sacar la basura",
    "Reservar vuelo",
    "Leer 20 páginas",
    "Pasear al perro",
];

pub(crate) fn reminders(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    list: &[Reminder<'_>],
) -> WidgetParts {
    reminders_widget(look, bounds, size, "Casa", list)
}

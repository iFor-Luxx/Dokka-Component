//! Cuatro aparatos de muestra.

use dokka_model::{BatteryKind, DeviceBattery};
use dokka_scene::Rect;
use dokka_widgets::battery_widget;
use dokka_widgets::{WidgetLook, WidgetParts, WidgetSize};

pub(crate) fn battery(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    reveal: f32,
) -> WidgetParts {
    let devices = [
        ("Portátil", BatteryKind::Computer, 96),
        ("Auriculares", BatteryKind::Headset, 64),
        ("Ratón", BatteryKind::Mouse, 18),
        ("Teclado", BatteryKind::Keyboard, 95),
    ]
    .map(|(name, kind, percent)| DeviceBattery {
        id: name.to_owned(),
        name: name.to_owned(),
        kind,
        percent,
        // El equipo está enchufado.
        charging: kind == BatteryKind::Computer,
        stale_minutes: None,
    });
    battery_widget(look, bounds, size, &devices, reveal)
}

//! Widget de baterías. En pequeño, el aparato principal: su anillo y su carga
//! en grande; en mediano, cuatro en fila; en grande, en lista con su nombre.

use std::sync::Arc;

use dokka_model::{BatteryKind, DeviceBattery};
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};

use crate::{WIDGET_MARGIN, WidgetLook, WidgetPalette, WidgetParts, WidgetSize, widget_palette};

const GREEN: Color = Color::rgba(52, 199, 89, 255);
const RED: Color = Color::rgba(255, 59, 48, 255);
/// Cuántos aparatos caben en mediano y grande.
const SLOTS: usize = 4;
/// Grosor del anillo respecto a su diámetro.
const STROKE: f32 = 0.11;
/// Puntos con los que se traza un anillo entero.
const STEPS: u16 = 240;
/// Hueco arriba para el rayo, en vueltas a cada lado.
const BOLT_GAP: f32 = 0.045;

fn icon(x: f32, y: f32, side: f32, drawing: Drawing) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: side / 2.0,
    }
}

fn device_drawing(kind: BatteryKind, color: Color) -> Drawing {
    match kind {
        BatteryKind::Computer => dokka_icons::battery_laptop_icon(color),
        BatteryKind::Mouse => dokka_icons::battery_mouse_icon(color),
        BatteryKind::Keyboard => dokka_icons::battery_keyboard_icon(color),
        BatteryKind::Headset => dokka_icons::battery_headset_icon(color),
        BatteryKind::Gamepad => dokka_icons::battery_gamepad_icon(color),
        BatteryKind::Other => dokka_icons::battery_accessory_icon(color),
    }
}

/// El arco de carga, desde las doce, y el rayo si está cargando. En un lienzo de
/// 100×100. Se traza con puntos muy juntos para que el borde salga liso.
fn arc(level: f32, charging: bool, color: Color) -> Drawing {
    let radius = 50.0 * (1.0 - STROKE);
    let width = 100.0 * STROKE;
    let level = level.clamp(0.0, 1.0);
    let mut shapes: Vec<Shape> = (0..=STEPS)
        .map(|step| f32::from(step) / f32::from(STEPS))
        .filter(|turn| *turn <= level)
        .filter(|turn| !charging || (BOLT_GAP..=1.0 - BOLT_GAP).contains(turn))
        .map(|turn| {
            let angle = turn * std::f32::consts::TAU;
            Shape::Circle {
                x: 50.0 + angle.sin() * radius,
                y: 50.0 - angle.cos() * radius,
                radius: width / 2.0,
                color,
            }
        })
        .collect();
    if charging {
        let at = |x: f32, y: f32| (50.0 + x, 50.0 - radius + y);
        for points in [
            [at(2.5, -9.0), at(-6.0, 1.5), at(1.0, 1.0)],
            [at(-2.5, 9.0), at(6.0, -1.5), at(-1.0, -1.0)],
        ] {
            shapes.push(Shape::Triangle { points, color });
        }
    }
    Drawing { shapes }
}

/// El anillo y el dibujo del aparato dentro. Sin aparato, solo la pista.
fn ring(
    palette: &WidgetPalette,
    (x, y, side): (f32, f32, f32),
    device: Option<&DeviceBattery>,
    reveal: f32,
    parts: &mut WidgetParts,
) {
    let track = Color {
        alpha: 40,
        ..palette.primary
    };
    parts.panels.push(Panel {
        bounds: Rect {
            x,
            y,
            width: side,
            height: side,
        },
        corner_radius: side / 2.0,
        border_width: side * STROKE,
        tint: Color { alpha: 0, ..track },
        border: track,
    });
    let Some(device) = device else {
        return;
    };
    let color = if !palette.colorful {
        palette.primary
    } else if device.charging || device.percent > 20 {
        GREEN
    } else {
        RED
    };
    let level = f32::from(device.percent) / 100.0 * reveal.clamp(0.0, 1.0);
    parts
        .icons
        .push(icon(x, y, side, arc(level, device.charging, color)));
    let inner = side * 0.67;
    let offset = (side - inner) / 2.0;
    let drawing = device_drawing(device.kind, palette.primary);
    parts
        .icons
        .push(icon(x + offset, y + offset, inner, drawing));
}

fn label(x: f32, y: f32, content: String, size: f32, color: Color, align: TextAlign) -> Text {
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

/// El contenido del widget. `reveal` va de 0 a 1 y llena los anillos.
pub fn battery_widget(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    devices: &[DeviceBattery],
    reveal: f32,
) -> WidgetParts {
    let palette = widget_palette(look);
    let mut parts = WidgetParts::default();
    match size {
        WidgetSize::Small => {
            let area = (bounds.x + 13.0, bounds.y + 15.0, 65.0);
            let device = devices.first();
            ring(&palette, area, device, reveal, &mut parts);
            if let Some(device) = device {
                parts.texts.push(label(
                    bounds.x + 12.0,
                    bounds.y + 129.0,
                    format!("{}%", device.percent),
                    42.0,
                    palette.primary,
                    TextAlign::Left,
                ));
            }
        }
        WidgetSize::Medium => {
            let side = 62.0;
            let cell = (bounds.width - WIDGET_MARGIN * 2.0) / SLOTS as f32;
            for slot in 0..SLOTS {
                let middle = bounds.x + WIDGET_MARGIN + (slot as f32 + 0.5) * cell;
                let area = (middle - side / 2.0, bounds.y + 32.0, side);
                let device = devices.get(slot);
                ring(&palette, area, device, reveal, &mut parts);
                if let Some(device) = device {
                    parts.texts.push(label(
                        middle,
                        bounds.y + 122.0,
                        format!("{}%", device.percent),
                        20.0,
                        palette.primary,
                        TextAlign::Center,
                    ));
                }
            }
        }
        WidgetSize::Large => {
            let row = (bounds.height - WIDGET_MARGIN * 2.0) / SLOTS as f32;
            for (slot, device) in devices.iter().take(SLOTS).enumerate() {
                let middle = bounds.y + WIDGET_MARGIN + (slot as f32 + 0.5) * row;
                let left = bounds.x + WIDGET_MARGIN;
                let area = (left, middle - 26.0, 52.0);
                ring(&palette, area, Some(device), reveal, &mut parts);
                parts.texts.push(label(
                    left + 66.0,
                    middle,
                    device.name.clone(),
                    15.0,
                    palette.primary,
                    TextAlign::Left,
                ));
                parts.texts.push(label(
                    bounds.x + bounds.width - WIDGET_MARGIN,
                    middle,
                    format!("{}%", device.percent),
                    18.0,
                    palette.secondary,
                    TextAlign::Right,
                ));
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slots_keep_their_track() {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 164.0,
            height: 164.0,
        };
        let parts = battery_widget(&WidgetLook::default(), bounds, WidgetSize::Medium, &[], 1.0);
        assert_eq!(parts.panels.len(), SLOTS);
    }
}

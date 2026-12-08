//! El contenido de la ventana Colores, medido de la imagen de la guía del Mac.

use std::sync::Arc;

use dokka_scene::{Bitmap, Color, Drawing, Icon, IconImage, Rect, Shape, Text, TextAlign};
use dokka_theme::Theme;

use crate::color::ColorValue;
use crate::layer::{Layer, checker, grow, rect, ringed, solid};

pub const PICKER_WIDTH: f32 = 260.0;
pub const PICKER_HEIGHT: f32 = 372.0;
const INSET: f32 = 16.0;
const BAR: f32 = 20.0;
const WHEEL: f32 = 170.0;
const SLOTS: usize = 30;
const PENCILS: usize = 24;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PickerTab {
    #[default]
    Wheel,
    Sliders,
    Pencils,
}

const TABS: [PickerTab; 3] = [PickerTab::Wheel, PickerTab::Sliders, PickerTab::Pencils];

pub struct PickerProps<'a> {
    pub tab: PickerTab,
    pub value: ColorValue,
    /// La rueda, de [`crate::color_wheel`] con el brillo de `value`.
    pub wheel: &'a Arc<Bitmap>,
    /// Los colores guardados; faltan hasta 30 casillas vacías.
    pub saved: &'a [Option<Color>],
    /// El cuentagotas está en uso.
    pub picking: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerHit {
    Tab(PickerTab),
    Wheel,
    Brightness,
    /// Rojo, verde o azul.
    Channel(usize),
    Hex,
    Pencil(usize),
    Opacity,
    /// El color actual: se arrastra a una casilla para guardarlo.
    Current,
    Eyedropper,
    Slot(usize),
}

/// Dónde está cada cosa.
#[derive(Debug, Clone)]
pub struct PickerLayout {
    pub tabs: [Rect; 3],
    pub wheel: Rect,
    pub brightness: Rect,
    pub channels: [Rect; 3],
    pub hex: Rect,
    pub pencils: [Rect; PENCILS],
    pub opacity: Rect,
    pub opacity_value: Rect,
    pub current: Rect,
    pub eyedropper: Rect,
    pub slots: [Rect; SLOTS],
}

/// El reparto con la esquina superior izquierda en `bounds`.
pub fn picker_layout(bounds: Rect) -> PickerLayout {
    let left = bounds.x + INSET;
    let top = bounds.y;
    let width = PICKER_WIDTH - INSET * 2.0;
    let middle = bounds.x + PICKER_WIDTH / 2.0;
    PickerLayout {
        tabs: std::array::from_fn(|i| rect(middle - 84.0 + 58.0 * i as f32, top, 52.0, 34.0)),
        wheel: rect(middle - WHEEL / 2.0, top + 44.0, WHEEL, WHEEL),
        brightness: rect(left, top + 226.0, width, BAR),
        channels: std::array::from_fn(|i| {
            rect(left + 18.0, top + 66.0 + 36.0 * i as f32, 162.0, BAR)
        }),
        hex: rect(middle - 40.0, top + 180.0, 100.0, 28.0),
        pencils: std::array::from_fn(|i| {
            let (row, column) = (i / 12, i % 12);
            rect(
                left + 19.0 * column as f32,
                top + 52.0 + 98.0 * row as f32,
                19.0,
                90.0,
            )
        }),
        opacity: rect(left, top + 272.0, width - 58.0, BAR),
        opacity_value: rect(left + width - 50.0, top + 269.0, 50.0, 26.0),
        current: rect(left, top + 314.0, 30.0, 26.0),
        eyedropper: rect(left + 3.0, top + 346.0, 24.0, 22.0),
        slots: std::array::from_fn(|i| {
            let (row, column) = (i / 10, i % 10);
            rect(
                left + 38.0 + 19.2 * column as f32,
                top + 314.0 + 19.0 * row as f32,
                16.0,
                16.0,
            )
        }),
    }
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay en el punto, en la pestaña `tab`.
pub fn picker_hit(bounds: Rect, tab: PickerTab, x: f32, y: f32) -> Option<PickerHit> {
    let at = picker_layout(bounds);
    let over = |area: Rect| contains(area, x, y);
    if let Some((tab, _)) = TABS.iter().zip(at.tabs).find(|(_, area)| over(*area)) {
        return Some(PickerHit::Tab(*tab));
    }
    let body = match tab {
        PickerTab::Wheel => {
            let radius = at.wheel.width / 2.0;
            let reach = (x - at.wheel.x - radius).hypot(y - at.wheel.y - radius);
            if reach <= radius {
                Some(PickerHit::Wheel)
            } else {
                over(at.brightness).then_some(PickerHit::Brightness)
            }
        }
        PickerTab::Sliders => {
            let channel = at.channels.iter().position(|a| over(grow(*a, 4.0)));
            channel
                .map(PickerHit::Channel)
                .or_else(|| over(at.hex).then_some(PickerHit::Hex))
        }
        PickerTab::Pencils => at
            .pencils
            .iter()
            .position(|a| over(*a))
            .map(PickerHit::Pencil),
    };
    body.or_else(|| over(at.opacity).then_some(PickerHit::Opacity))
        .or_else(|| over(at.current).then_some(PickerHit::Current))
        .or_else(|| over(at.eyedropper).then_some(PickerHit::Eyedropper))
        .or_else(|| {
            let slot = at.slots.iter().position(|a| over(grow(*a, 1.5)));
            slot.map(PickerHit::Slot)
        })
}

/// Cuánto de la barra queda a la izquierda de `x`. El tirador no sale de ella.
fn along(bar: Rect, x: f32) -> f32 {
    let room = (bar.width - bar.height).max(1.0);
    ((x - bar.x - bar.height / 2.0) / room).clamp(0.0, 1.0)
}

/// El valor al arrastrar por la rueda o una barra; `None` si `hit` no es una.
pub fn picker_drag(
    bounds: Rect,
    hit: PickerHit,
    value: ColorValue,
    x: f32,
    y: f32,
) -> Option<ColorValue> {
    let at = picker_layout(bounds);
    match hit {
        PickerHit::Wheel => {
            let radius = at.wheel.width / 2.0;
            let (dx, dy) = (x - at.wheel.x - radius, y - at.wheel.y - radius);
            let turns = (-dy).atan2(dx) / std::f32::consts::TAU;
            Some(ColorValue {
                hue: turns.rem_euclid(1.0),
                saturation: (dx.hypot(dy) / radius).min(1.0),
                ..value
            })
        }
        // El brillo va de lleno (izquierda) a negro.
        PickerHit::Brightness => Some(ColorValue {
            brightness: 1.0 - along(at.brightness, x),
            ..value
        }),
        PickerHit::Opacity => Some(ColorValue {
            alpha: along(at.opacity, x),
            ..value
        }),
        PickerHit::Channel(index) => {
            let bar = *at.channels.get(index)?;
            let mut color = value.to_color();
            let level = (along(bar, x) * 255.0).round() as u8;
            match index {
                0 => color.red = level,
                1 => color.green = level,
                _ => color.blue = level,
            }
            Some(ColorValue {
                alpha: value.alpha,
                ..ColorValue::from_color(color)
            })
        }
        _ => None,
    }
}

/// Los 24 lápices: grises y la vuelta de tonos.
pub fn pencil_color(index: usize) -> Color {
    if index < 6 {
        let grey = (index * 51) as u8;
        return Color::rgba(grey, grey, grey, 255);
    }
    let step = index - 6;
    ColorValue {
        hue: (step % 9) as f32 / 9.0,
        saturation: if step < 9 { 0.9 } else { 0.5 },
        brightness: if step < 9 { 0.85 } else { 1.0 },
        alpha: 1.0,
    }
    .to_color()
}

fn drawing(area: Rect, side: f32, shapes: Vec<Shape>) -> Icon {
    Icon {
        x: area.x + (area.width - side) / 2.0,
        y: area.y + (area.height - side) / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// Un lápiz de punta hacia arriba, en un lienzo de 100.
fn pencil(color: Color) -> Vec<Shape> {
    vec![
        Shape::Triangle {
            points: [(50.0, 0.0), (41.0, 20.0), (59.0, 20.0)],
            color: Color::rgba(226, 194, 150, 255),
        },
        Shape::Triangle {
            points: [(50.0, 0.0), (46.0, 9.0), (54.0, 9.0)],
            color,
        },
        Shape::RoundedRect {
            x: 41.0,
            y: 20.0,
            width: 18.0,
            height: 80.0,
            radius: 2.0,
            color,
        },
        Shape::RoundedRect {
            x: 41.0,
            y: 20.0,
            width: 5.0,
            height: 80.0,
            radius: 0.0,
            color: Color::rgba(255, 255, 255, 60),
        },
    ]
}

fn eyedropper(ink: Color) -> Vec<Shape> {
    let line = |from, to, width| Shape::Line {
        from,
        to,
        width,
        color: ink,
    };
    vec![
        line((22.0, 78.0), (60.0, 40.0), 13.0),
        line((50.0, 26.0), (74.0, 50.0), 11.0),
        line((66.0, 34.0), (80.0, 20.0), 24.0),
        Shape::Circle {
            x: 17.0,
            y: 83.0,
            radius: 6.0,
            color: ink,
        },
    ]
}

/// Una barra de degradado con su tirador en `at` (0 a 1).
fn bar(
    layers: &mut Vec<Layer>,
    bounds: Rect,
    at: f32,
    thumb: Color,
    clear: bool,
    color: impl Fn(f32) -> Color,
) {
    let slices = (bounds.width / 3.0).round().max(1.0) as usize;
    let step = bounds.width / slices as f32;
    let mut panels = if clear {
        checker(bounds, bounds.height / 3.0)
    } else {
        Vec::new()
    };
    panels.extend((0..slices).map(|i| {
        let x = bounds.x + step * i as f32;
        let t = (i as f32 + 0.5) / slices as f32;
        // Se solapan un poco, salvo si el color deja ver el fondo.
        let width = if clear { step } else { step + 0.6 };
        solid(rect(x, bounds.y, width, bounds.height), 0.0, color(t))
    }));
    layers.push(Layer::Clip {
        bounds,
        radius: bounds.height / 2.0,
        panels,
    });
    let side = bounds.height;
    let knob = rect(
        bounds.x + (bounds.width - side) * at.clamp(0.0, 1.0),
        bounds.y,
        side,
        side,
    );
    layers.push(ringed(
        grow(knob, -0.5),
        side / 2.0,
        thumb,
        Color::rgba(255, 255, 255, 255),
        3.0,
    ));
}

fn label(x: f32, center_y: f32, content: String, color: Color, align: TextAlign) -> Layer {
    Layer::Text(Text {
        x,
        center_y,
        content,
        size: 12.0,
        is_bold: false,
        color,
        align,
    })
}

/// El contenido del selector con la esquina superior izquierda en `bounds`.
pub fn color_picker(theme: &Theme, bounds: Rect, props: &PickerProps) -> Vec<Layer> {
    let colors = &theme.settings;
    let ink = colors.row_text;
    let soft = Color { alpha: 140, ..ink };
    let at = picker_layout(bounds);
    let value = props.value;
    let full = ColorValue {
        alpha: 1.0,
        ..value
    };
    let now = value.to_color();
    let opaque = full.to_color();
    let mut layers = Vec::new();

    for (tab, area) in TABS.iter().zip(at.tabs) {
        if *tab == props.tab {
            let grey = Color { alpha: 24, ..ink };
            layers.push(Layer::Panel(solid(area, 9.0, grey)));
        }
        match tab {
            PickerTab::Wheel => layers.push(Layer::Icon(Icon {
                x: area.x + 15.0,
                y: area.y + 6.0,
                side: 22.0,
                image: Some(IconImage::Pixels(Arc::clone(props.wheel))),
                placeholder: Color::rgba(0, 0, 0, 0),
                placeholder_radius: 0.0,
            })),
            PickerTab::Sliders => {
                let hues = [(230, 70, 70), (70, 180, 90), (60, 120, 235)];
                for (i, (r, g, b)) in hues.into_iter().enumerate() {
                    let y = area.y + 9.0 + 7.0 * i as f32;
                    let line = rect(area.x + 14.0, y, 24.0, 3.0);
                    layers.push(Layer::Panel(solid(line, 1.5, Color::rgba(r, g, b, 255))));
                    let knob = rect(area.x + 18.0 + 6.0 * i as f32, y - 1.5, 6.0, 6.0);
                    layers.push(ringed(knob, 3.0, colors.window, soft, 1.0));
                }
            }
            PickerTab::Pencils => {
                for (i, index) in [7, 9, 11].into_iter().enumerate() {
                    let slot = rect(area.x + 13.0 + 9.0 * i as f32, area.y + 5.0, 8.0, 24.0);
                    layers.push(Layer::Icon(drawing(
                        slot,
                        24.0,
                        pencil(pencil_color(index)),
                    )));
                }
            }
        }
    }

    match props.tab {
        PickerTab::Wheel => {
            layers.push(Layer::Icon(Icon {
                x: at.wheel.x,
                y: at.wheel.y,
                side: at.wheel.width,
                image: Some(IconImage::Pixels(Arc::clone(props.wheel))),
                placeholder: Color::rgba(0, 0, 0, 0),
                placeholder_radius: 0.0,
            }));
            let radius = at.wheel.width / 2.0;
            let (sin, cos) = (value.hue * std::f32::consts::TAU).sin_cos();
            let reach = value.saturation * radius;
            let mark = rect(
                at.wheel.x + radius + cos * reach - 6.0,
                at.wheel.y + radius - sin * reach - 6.0,
                12.0,
                12.0,
            );
            layers.push(ringed(
                grow(mark, 1.0),
                7.0,
                Color::rgba(0, 0, 0, 0),
                Color::rgba(0, 0, 0, 150),
                1.0,
            ));
            layers.push(ringed(
                mark,
                6.0,
                opaque,
                Color::rgba(255, 255, 255, 255),
                2.0,
            ));
            let at_black = 1.0 - value.brightness;
            bar(&mut layers, at.brightness, at_black, opaque, false, |t| {
                ColorValue {
                    brightness: 1.0 - t,
                    ..full
                }
                .to_color()
            });
        }
        PickerTab::Sliders => {
            let levels = [opaque.red, opaque.green, opaque.blue];
            for (i, (area, name)) in at.channels.iter().zip(["R", "G", "B"]).enumerate() {
                let middle = area.y + area.height / 2.0;
                layers.push(label(
                    area.x - 14.0,
                    middle,
                    name.to_owned(),
                    soft,
                    TextAlign::Left,
                ));
                let level = levels.get(i).copied().unwrap_or_default();
                bar(
                    &mut layers,
                    *area,
                    f32::from(level) / 255.0,
                    opaque,
                    false,
                    |t| {
                        let mut color = opaque;
                        let moved = (t * 255.0) as u8;
                        match i {
                            0 => color.red = moved,
                            1 => color.green = moved,
                            _ => color.blue = moved,
                        }
                        color
                    },
                );
                layers.push(label(
                    area.x + area.width + 34.0,
                    middle,
                    level.to_string(),
                    ink,
                    TextAlign::Right,
                ));
            }
            let middle = at.hex.y + at.hex.height / 2.0;
            layers.push(label(
                at.hex.x - 10.0,
                middle,
                "Hex  #".to_owned(),
                soft,
                TextAlign::Right,
            ));
            layers.push(ringed(at.hex, 8.0, colors.card, colors.card_border, 1.0));
            layers.push(label(
                at.hex.x + 10.0,
                middle,
                value.hex(),
                ink,
                TextAlign::Left,
            ));
        }
        PickerTab::Pencils => {
            for (index, area) in at.pencils.iter().enumerate() {
                let color = pencil_color(index);
                // El elegido asoma.
                let lift = if color == opaque { 6.0 } else { 0.0 };
                let slot = rect(area.x, area.y - lift, area.width, area.height);
                layers.push(Layer::Icon(drawing(slot, slot.height, pencil(color))));
            }
        }
    }

    layers.push(label(
        at.opacity.x,
        at.opacity.y - 11.0,
        "Opacidad".to_owned(),
        soft,
        TextAlign::Left,
    ));
    bar(&mut layers, at.opacity, value.alpha, opaque, true, |t| {
        Color {
            alpha: (t * 255.0) as u8,
            ..opaque
        }
    });
    layers.push(ringed(
        at.opacity_value,
        8.0,
        colors.card,
        colors.card_border,
        1.0,
    ));
    layers.push(label(
        at.opacity_value.x + at.opacity_value.width / 2.0,
        at.opacity_value.y + at.opacity_value.height / 2.0,
        format!("{}%", (value.alpha * 100.0).round()),
        ink,
        TextAlign::Center,
    ));

    let line = rect(
        bounds.x + INSET,
        at.current.y - 11.0,
        PICKER_WIDTH - INSET * 2.0,
        1.0,
    );
    layers.push(Layer::Panel(solid(line, 0.0, colors.divider)));
    let mut under = checker(at.current, 8.0);
    under.push(solid(at.current, 0.0, now));
    layers.push(Layer::Clip {
        bounds: at.current,
        radius: 7.0,
        panels: under,
    });
    if props.picking {
        let grey = Color { alpha: 36, ..ink };
        layers.push(Layer::Panel(solid(at.eyedropper, 6.0, grey)));
    }
    layers.push(Layer::Icon(drawing(at.eyedropper, 17.0, eyedropper(soft))));
    for (index, area) in at.slots.iter().enumerate() {
        let saved = props.saved.get(index).copied().flatten();
        layers.push(ringed(
            *area,
            4.0,
            saved.unwrap_or(colors.card),
            Color::rgba(128, 128, 128, 90),
            1.0,
        ));
    }
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_the_wheel_to_its_top_right_gives_yellow() {
        let bounds = rect(0.0, 0.0, PICKER_WIDTH, PICKER_HEIGHT);
        let at = picker_layout(bounds);
        let (cx, cy) = (at.wheel.x + 85.0, at.wheel.y + 85.0);
        let white = ColorValue {
            brightness: 1.0,
            alpha: 1.0,
            ..ColorValue::default()
        };
        let (x, y) = (cx + 85.0 * 0.5, cy - 85.0 * 0.866);
        let picked = picker_drag(bounds, PickerHit::Wheel, white, x, y);
        assert_eq!(picked.map(ColorValue::hex).as_deref(), Some("FFFF00"));
    }
}

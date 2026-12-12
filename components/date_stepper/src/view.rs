use std::sync::Arc;

use dokka_liquid::Liquid;
use dokka_scene::{Color, Divider, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

/// Inicio y ancho de cada número dentro de la caja, sin su margen.
const FIELDS: [(f32, f32); 5] = [
    (0.0, 20.0),
    (28.0, 20.0),
    (56.0, 34.0),
    (102.0, 20.0),
    (130.0, 20.0),
];
/// Separadores: posición del centro y signo.
const MARKS: [(f32, &str); 3] = [(24.0, "/"), (52.0, "/"), (126.0, ":")];

/// Lo que necesita el control.
#[derive(Debug, Clone, Copy, Default)]
pub struct DateStepperProps {
    /// Día, mes, año (dos cifras), hora y minuto.
    pub values: [u16; 5],
    /// Campo resaltado, si el control tiene el foco.
    pub selected: Option<usize>,
    /// Flecha que se mantiene: 1 la de subir, -1 la de bajar.
    pub held: Option<i8>,
    /// Movimiento de la cápsula de flechas; `Liquid::default()` la deja quieta.
    pub liquid: Liquid,
}

/// Lo que se dibuja, en este orden.
#[derive(Debug, Clone)]
pub struct DateStepper {
    /// Caja, resaltado del campo, cápsula de flechas y flecha pulsada. La
    /// cápsula es la tercera: quien quiera darle sombra la tiene ahí.
    pub panels: [Panel; 4],
    pub divider: Divider,
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
}

/// Qué hay en un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateHit {
    /// Un número: día, mes, año, hora o minuto.
    Field(usize),
    /// Una flecha: 1 sube, -1 baja.
    Step(i8),
}

/// Cápsula de flechas en reposo, a la derecha de `row`.
pub fn date_stepper_control(row: Rect) -> Rect {
    Rect {
        x: row.x + row.width - measures::CONTENT_PADDING - measures::DATETIME_STEPPER_WIDTH,
        y: row.y + (row.height - measures::DATETIME_STEPPER_HEIGHT) / 2.0,
        width: measures::DATETIME_STEPPER_WIDTH,
        height: measures::DATETIME_STEPPER_HEIGHT,
    }
}

/// Mitades de la cápsula: subir y bajar.
pub fn date_stepper_arrows(row: Rect) -> [Rect; 2] {
    halves(date_stepper_control(row))
}

fn halves(bounds: Rect) -> [Rect; 2] {
    let up = Rect {
        height: bounds.height / 2.0,
        ..bounds
    };
    [
        up,
        Rect {
            y: up.y + up.height,
            ..up
        },
    ]
}

/// Caja que contiene los números.
fn box_bounds(row: Rect) -> Rect {
    let width = measures::DATETIME_BOX_WIDTH;
    Rect {
        x: date_stepper_control(row).x - measures::DATETIME_STEPPER_GAP - width,
        y: row.y + (row.height - measures::DATETIME_BOX_HEIGHT) / 2.0,
        width,
        height: measures::DATETIME_BOX_HEIGHT,
    }
}

/// Zona de un número, de 0 (día) a 4 (minuto).
pub fn date_stepper_field(row: Rect, field: usize) -> Rect {
    let boxed = box_bounds(row);
    let (start, width) = FIELDS.get(field).copied().unwrap_or((0.0, 0.0));
    Rect {
        x: boxed.x + measures::DATETIME_BOX_PADDING + start,
        y: boxed.y + 3.0,
        width,
        height: boxed.height - 6.0,
    }
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Número o flecha que hay en el punto.
pub fn date_stepper_hit(row: Rect, x: f32, y: f32) -> Option<DateHit> {
    for (area, step) in date_stepper_arrows(row).into_iter().zip([1, -1]) {
        if contains(area, x, y) {
            return Some(DateHit::Step(step));
        }
    }
    (0..FIELDS.len())
        .find(|field| contains(date_stepper_field(row, *field), x, y))
        .map(DateHit::Field)
}

fn chevron(color: Color, up: bool) -> Drawing {
    let (ends, tip) = if up { (64.0, 36.0) } else { (36.0, 64.0) };
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 12.0,
        color,
    };
    Drawing {
        shapes: vec![
            line((24.0, ends), (50.0, tip)),
            line((50.0, tip), (76.0, ends)),
        ],
    }
}

/// `from` aclarado hacia blanco según la luz. Un fondo oscuro se aclara menos, para que sus
/// flechas claras no se pierdan al encenderse.
fn lit(from: Color, light: f32) -> Color {
    let brightness = (u16::from(from.red) + u16::from(from.green) + u16::from(from.blue)) / 3;
    let light = if brightness < 128 { light * 0.3 } else { light };
    let channel = |value: u8| (f32::from(value) + (255.0 - f32::from(value)) * light) as u8;
    Color {
        red: channel(from.red),
        green: channel(from.green),
        blue: channel(from.blue),
        alpha: channel(from.alpha),
    }
}

/// El control, alineado a la derecha de `row`.
pub fn date_stepper(theme: &Theme, row: Rect, props: &DateStepperProps) -> DateStepper {
    let colors = &theme.settings;
    let boxed = box_bounds(row);
    let rest = date_stepper_control(row);
    let capsule = props.liquid.bounds(rest);
    let nothing = Rect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };
    let flat = |bounds: Rect, corner_radius: f32, tint: Color| Panel {
        bounds,
        corner_radius,
        border_width: 0.0,
        tint,
        border: tint,
    };
    let selected = props.selected.filter(|field| *field < FIELDS.len());
    let arrows = halves(capsule);
    let pressed = match props.held {
        Some(1) => arrows[0],
        Some(-1) => arrows[1],
        _ => nothing,
    };
    let panels = [
        Panel {
            bounds: boxed,
            corner_radius: measures::DATETIME_BOX_RADIUS,
            border_width: 1.0,
            tint: colors.segment_selected,
            border: colors.card_border,
        },
        flat(
            selected.map_or(nothing, |field| date_stepper_field(row, field)),
            measures::DATETIME_BOX_RADIUS - 3.0,
            colors.selection,
        ),
        Panel {
            bounds: capsule,
            corner_radius: capsule.width / 2.0,
            border_width: 1.0,
            tint: lit(theme.nav_pill.background, props.liquid.glow()),
            border: colors.card_border,
        },
        flat(pressed, capsule.width / 2.0, theme.nav_pill.hover),
    ];
    let line_width = capsule.width * 0.55;
    let divider = Divider {
        bounds: Rect {
            x: capsule.x + (capsule.width - line_width) / 2.0,
            y: capsule.y + capsule.height / 2.0 - 0.5,
            width: line_width,
            height: 1.0,
        },
        color: theme.nav_pill.divider,
    };
    let side = measures::DATETIME_CHEVRON_SIDE * (capsule.height / rest.height);
    let icons = arrows
        .into_iter()
        .zip([true, false])
        .map(|(area, up)| Icon {
            x: area.x + (area.width - side) / 2.0,
            y: area.y + (area.height - side) / 2.0 + if up { 0.5 } else { -0.5 },
            side,
            image: Some(IconImage::Drawing(Arc::new(chevron(colors.row_text, up)))),
            placeholder: colors.row_text,
            placeholder_radius: 0.0,
        })
        .collect();

    let middle = row.y + row.height / 2.0;
    let text = |x: f32, content: String, color: Color| Text {
        x,
        center_y: middle,
        content,
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: false,
        color,
        align: TextAlign::Center,
    };
    let mut texts: Vec<Text> = MARKS
        .into_iter()
        .map(|(at, mark)| {
            let x = boxed.x + measures::DATETIME_BOX_PADDING + at;
            text(x, mark.to_owned(), colors.card_text)
        })
        .collect();
    for (field, value) in props.values.into_iter().enumerate() {
        let area = date_stepper_field(row, field);
        let content = if field == 2 {
            format!("20{value:02}")
        } else {
            format!("{value:02}")
        };
        let color = if selected == Some(field) {
            colors.row_text_selected
        } else {
            colors.row_text
        };
        texts.push(text(area.x + area.width / 2.0, content, color));
    }
    DateStepper {
        panels,
        divider,
        icons,
        texts,
    }
}

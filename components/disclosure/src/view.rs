use std::sync::Arc;

use dokka_liquid::Liquid;
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::Theme;

/// Lado del botón.
pub const BUTTON_SIDE: f32 = 26.0;
const BUTTON_RADIUS: f32 = 8.0;
/// Alto del título de un grupo: es lo que se pulsa.
pub const GROUP_HEADER: f32 = 44.0;
const GROUP_RADIUS: f32 = 14.0;
const INSET: f32 = 14.0;
const CHEVRON: f32 = 11.0;
/// Cuánto se aclara el botón pulsado.
const LIGHT: f32 = 0.18;

/// Una flecha de dos trazos en un lienzo de 100, centrada en `center`.
fn chevron(center: (f32, f32), side: f32, points: [(f32, f32); 3], color: Color) -> Icon {
    let [a, b, c] = points;
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 13.0,
        color,
    };
    Icon {
        x: center.0 - side / 2.0,
        y: center.1 - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing {
            shapes: vec![line(a, b), line(b, c)],
        }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// La flecha hacia la derecha, girada un cuarto de vuelta según `open`.
fn turned(open: f32) -> [(f32, f32); 3] {
    let (sin, cos) = (open.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin_cos();
    [(36.0, 20.0), (68.0, 50.0), (36.0, 80.0)].map(|(x, y): (f32, f32)| {
        let (dx, dy) = (x - 50.0, y - 50.0);
        (50.0 + dx * cos - dy * sin, 50.0 + dx * sin + dy * cos)
    })
}

/// La flecha y su texto desde `x`, centrados en `center_y`. El texto dice lo
/// que se muestra («Opciones avanzadas»).
pub fn disclosure_triangle(
    theme: &Theme,
    x: f32,
    center_y: f32,
    label: &str,
    open: f32,
) -> (Icon, Text) {
    let ink = theme.settings.row_text;
    let soft = Color { alpha: 150, ..ink };
    let arrow = chevron((x + CHEVRON / 2.0, center_y), CHEVRON, turned(open), soft);
    let text = Text {
        x: x + CHEVRON + 8.0,
        center_y,
        content: label.to_owned(),
        size: 13.0,
        is_bold: false,
        color: ink,
        align: TextAlign::Left,
    };
    (arrow, text)
}

/// El botón en `bounds` (de lado [`BUTTON_SIDE`]): su flecha mira abajo cerrado
/// y arriba abierto. De cristal: se pinta como gota.
pub fn disclosure_button(theme: &Theme, bounds: Rect, open: f32, liquid: Liquid) -> (Panel, Icon) {
    let colors = &theme.settings;
    let body = liquid.bounds(bounds);
    let grown = body.height / bounds.height.max(1.0);
    let glow = liquid.glow() * LIGHT;
    let light = |value: u8| (f32::from(value) + (255.0 - f32::from(value)) * glow) as u8;
    let panel = Panel {
        bounds: body,
        corner_radius: BUTTON_RADIUS * grown,
        border_width: 1.0,
        tint: Color {
            red: light(colors.card.red),
            green: light(colors.card.green),
            blue: light(colors.card.blue),
            alpha: light(colors.card.alpha),
        },
        border: colors.card_border,
    };
    // La flecha se aplana y se da la vuelta.
    let flip = 1.0 - 2.0 * open.clamp(0.0, 1.0);
    let points = [(20.0, 36.0), (50.0, 66.0), (80.0, 36.0)]
        .map(|(x, y): (f32, f32)| (x, 50.0 + (y - 50.0) * flip));
    let center = (body.x + body.width / 2.0, body.y + body.height / 2.0);
    let side = 12.0 * (1.0 + (grown - 1.0) * 0.35);
    (panel, chevron(center, side, points, colors.row_text))
}

/// Un grupo colocado.
#[derive(Debug, Clone)]
pub struct GroupParts {
    pub card: Panel,
    pub title: Text,
    pub arrow: Icon,
    /// Línea bajo el título, cuando hay algo debajo.
    pub divider: Option<Panel>,
    /// El título entero se pulsa.
    pub header: Rect,
    /// Lo que ha salido del contenido: recorta ahí.
    pub content: Rect,
}

/// Una tarjeta con su esquina superior izquierda en `(x, y)`, cuyo contenido
/// mide `inner` de alto. El siguiente grupo va bajo `card.bounds`.
pub fn disclosure_group(
    theme: &Theme,
    (x, y): (f32, f32),
    width: f32,
    title: &str,
    inner: f32,
    open: f32,
) -> GroupParts {
    let colors = &theme.settings;
    let open = open.clamp(0.0, 1.0);
    let revealed = inner * open;
    let middle = y + GROUP_HEADER / 2.0;
    let header = Rect {
        x,
        y,
        width,
        height: GROUP_HEADER,
    };
    let soft = Color {
        alpha: 140,
        ..colors.row_text
    };
    GroupParts {
        card: Panel {
            bounds: Rect {
                height: GROUP_HEADER + revealed,
                ..header
            },
            corner_radius: GROUP_RADIUS,
            border_width: 1.0,
            tint: colors.card,
            border: colors.card_border,
        },
        title: Text {
            x: x + INSET,
            center_y: middle,
            content: title.to_owned(),
            size: 13.0,
            is_bold: true,
            color: colors.row_text,
            align: TextAlign::Left,
        },
        arrow: chevron(
            (x + width - INSET - CHEVRON / 2.0, middle),
            CHEVRON,
            turned(open),
            soft,
        ),
        divider: (revealed > 1.0).then_some(Panel {
            bounds: Rect {
                x: x + INSET,
                y: y + GROUP_HEADER,
                width: width - INSET * 2.0,
                height: 1.0,
            },
            corner_radius: 0.0,
            border_width: 0.0,
            tint: colors.divider,
            border: colors.divider,
        }),
        header,
        content: Rect {
            y: y + GROUP_HEADER,
            height: revealed,
            ..header
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_triangle_ends_pointing_down() {
        let [a, tip, b] = turned(1.0);
        assert!(tip.1 > a.1 && tip.1 > b.1);
        assert!((tip.0 - 50.0).abs() < 0.01);
    }
}

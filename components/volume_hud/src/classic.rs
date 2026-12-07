use dokka_scene::{Color, Drawing, Icon, Panel, Rect, Shape};
use dokka_theme::Theme;

use crate::parts::{bar, icon};
use crate::{VOLUME_HUD_STEPS, VolumeHudProps};

/// Centro del dibujo grande, desde arriba.
const GLYPH_CENTER: f32 = 84.0;
const GLYPH_SIDE: f32 = 100.0;
const TRACK_LEFT: f32 = 24.0;
/// Del centro de los cuadritos al borde de abajo.
const TRACK_BOTTOM: f32 = 29.0;
const SQUARE: f32 = 8.0;
const GAP: f32 = 1.6;
/// Grosor de las ondas del altavoz, en el lienzo de 100.
const STROKE: f32 = 7.5;

/// Una onda: un arco de puntos muy juntos con centro en el del lienzo.
fn wave(radius: f32, color: Color) -> impl Iterator<Item = Shape> {
    const HALF: f32 = 0.70;
    (0..=60u8).map(move |step| {
        let angle = HALF * (f32::from(step) / 30.0 - 1.0);
        Shape::Circle {
            x: 50.0 + angle.cos() * radius,
            y: 50.0 + angle.sin() * radius,
            radius: STROKE / 2.0,
            color,
        }
    })
}

/// El altavoz relleno, con más ondas cuanto más alto, o una equis en silencio.
pub(crate) fn speaker(level: f32, muted: bool, color: Color) -> Drawing {
    let mut shapes = vec![
        Shape::RoundedRect {
            x: 5.0,
            y: 34.0,
            width: 18.0,
            height: 33.0,
            radius: 5.0,
            color,
        },
        Shape::Triangle {
            points: [(19.0, 34.0), (53.0, 15.0), (53.0, 85.0)],
            color,
        },
        Shape::Triangle {
            points: [(19.0, 34.0), (53.0, 85.0), (19.0, 67.0)],
            color,
        },
        // Tapa la costura entre los dos triángulos.
        Shape::Line {
            from: (20.0, 35.5),
            to: (52.0, 83.5),
            width: 1.5,
            color,
        },
    ];
    if muted {
        for (from, to) in [(38.0, 62.0), (62.0, 38.0)] {
            shapes.push(Shape::Line {
                from: (66.0, from),
                to: (90.0, to),
                width: STROKE,
                color,
            });
        }
    } else {
        for (radius, from) in [(23.0, 0.0), (42.0, 0.34), (60.0, 0.67)] {
            if level > from {
                shapes.extend(wave(radius, color));
            }
        }
    }
    Drawing { shapes }
}

/// El cuadrado: dibujo grande y una fila de cuadritos.
pub(crate) fn content(
    theme: &Theme,
    bounds: Rect,
    props: &VolumeHudProps,
) -> (Vec<Panel>, Vec<Icon>) {
    let color = theme.tray.text;
    let row = bounds.y + bounds.height - TRACK_BOTTOM;
    let filled = props.shown() * f32::from(VOLUME_HUD_STEPS);
    let mut panels = Vec::new();
    let mut square = |x: f32, width: f32, tint: Color| {
        panels.push(Panel {
            corner_radius: 0.5,
            ..bar(x, row, width, SQUARE, tint)
        });
    };
    for step in 0..VOLUME_HUD_STEPS {
        let x = bounds.x + TRACK_LEFT + f32::from(step) * (SQUARE + GAP);
        square(x, SQUARE, theme.tray.track);
        let part = (filled - f32::from(step)).clamp(0.0, 1.0);
        if part > 0.01 {
            square(x, SQUARE * part, color);
        }
    }
    let glyph = icon(
        bounds.x + bounds.width / 2.0,
        bounds.y + GLYPH_CENTER,
        GLYPH_SIDE,
        speaker(props.level, props.muted, color),
    );
    (panels, vec![glyph])
}

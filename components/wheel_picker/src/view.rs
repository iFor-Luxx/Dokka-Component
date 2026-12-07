use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use crate::wheel::Wheel;

/// Alto de una opción en el centro del tambor.
pub const WHEEL_ROW: f32 = 34.0;
/// Alto que ocupan las ruedas.
pub const WHEEL_HEIGHT: f32 = 196.0;
/// Giro del tambor por cada opción, en radianes (20°).
const ANGLE: f32 = 0.349;
/// Desde aquí la opción queda de canto y no se dibuja.
const HIDDEN: f32 = 1.38;
const TEXT_SIZE: f32 = 20.0;
const BAND_MARGIN: f32 = 16.0;
const BAND_RADIUS: f32 = 15.0;
/// La franja es el gris del cursor encima, más suave.
const BAND_STRENGTH: f32 = 0.55;
/// Lo más que se aplasta una opción de canto.
const FLATTEST: f32 = 0.3;

/// Una columna: sus textos, su estado y su ancho.
#[derive(Debug, Clone, Copy)]
pub struct WheelColumn<'a> {
    pub items: &'a [String],
    pub wheel: &'a Wheel,
    pub width: f32,
}

/// Lo que se dibuja, en este orden.
#[derive(Debug, Clone)]
pub struct WheelParts {
    /// Franja plana sobre la que queda la opción elegida.
    pub band: Panel,
    pub texts: Vec<Text>,
    /// Alto de cada texto, de 0 a 1: se aplastan al girar con el tambor.
    pub squash: Vec<f32>,
}

/// Las columnas, centradas en (`center_x`, `center_y`).
pub fn wheel_columns(
    theme: &Theme,
    center_x: f32,
    center_y: f32,
    columns: &[WheelColumn<'_>],
) -> WheelParts {
    let width: f32 = columns.iter().map(|column| column.width).sum();
    let hover = theme.settings.hover;
    let band_tint = Color {
        alpha: (f32::from(hover.alpha) * BAND_STRENGTH) as u8,
        ..hover
    };
    let band = Panel {
        bounds: Rect {
            x: center_x - width / 2.0 - BAND_MARGIN,
            y: center_y - WHEEL_ROW / 2.0,
            width: width + BAND_MARGIN * 2.0,
            height: WHEEL_ROW,
        },
        corner_radius: BAND_RADIUS,
        border_width: 0.0,
        tint: band_tint,
        border: band_tint,
    };
    let radius = WHEEL_ROW / ANGLE;
    let mut texts = Vec::new();
    let mut squash = Vec::new();
    let mut left = center_x - width / 2.0;
    for column in columns {
        let x = left + column.width / 2.0;
        left += column.width;
        let len = column.items.len() as i32;
        if len == 0 {
            continue;
        }
        let position = column.wheel.position();
        let nearest = position.round() as i32;
        for row in nearest - 4..=nearest + 4 {
            let angle = (row as f32 - position) * ANGLE;
            if angle.abs() >= HIDDEN || (!column.wheel.loops() && !(0..len).contains(&row)) {
                continue;
            }
            let Some(item) = column.items.get(row.rem_euclid(len) as usize) else {
                continue;
            };
            // La que está sobre la franja va en negro; las demás se apagan
            // según se alejan.
            let facing = angle.cos();
            let color = if angle.abs() < ANGLE / 2.0 {
                theme.settings.row_text
            } else {
                let muted = theme.settings.card_text;
                let alpha = f32::from(muted.alpha) * facing * facing;
                Color {
                    alpha: alpha as u8,
                    ..muted
                }
            };
            squash.push(facing.max(FLATTEST));
            texts.push(Text {
                x,
                center_y: center_y + radius * angle.sin(),
                content: item.clone(),
                size: TEXT_SIZE * (0.85 + 0.15 * facing),
                is_bold: false,
                color,
                align: TextAlign::Center,
            });
        }
    }
    WheelParts {
        band,
        texts,
        squash,
    }
}

/// Columna bajo `x`, con las columnas de esos anchos centradas en `center_x`.
pub fn wheel_column_at(center_x: f32, widths: &[f32], x: f32) -> Option<usize> {
    let mut left = center_x - widths.iter().sum::<f32>() / 2.0;
    widths.iter().position(|width| {
        let found = x >= left && x < left + width;
        left += width;
        found
    })
}

/// Filas que separan `y` del centro, para [`Wheel::release`].
pub fn wheel_offset(center_y: f32, y: f32) -> f32 {
    let radius = WHEEL_ROW / ANGLE;
    ((y - center_y) / radius).clamp(-1.0, 1.0).asin() / ANGLE
}

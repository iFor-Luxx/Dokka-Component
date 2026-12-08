//! Piezas de dibujo comunes de los tres escenarios.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_web_canvas::{paint_panel, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Un rectángulo redondeado de un color, con borde opcional.
pub(crate) fn block(
    ctx: &CanvasRenderingContext2d,
    bounds: Rect,
    radius: f32,
    tint: Color,
    border: Option<Color>,
) -> Result<(), JsValue> {
    paint_panel(
        ctx,
        &Panel {
            bounds,
            corner_radius: radius,
            border_width: if border.is_some() { 0.8 } else { 0.0 },
            tint,
            border: border.unwrap_or(tint),
        },
    )
}

pub(crate) fn words(
    ctx: &CanvasRenderingContext2d,
    content: &str,
    at: (f32, f32),
    size: f32,
    is_bold: bool,
    color: Color,
) -> Result<(), JsValue> {
    paint_text(
        ctx,
        &Text {
            x: at.0,
            center_y: at.1,
            content: content.to_owned(),
            size,
            is_bold,
            color,
            align: TextAlign::Left,
        },
    )
}

pub(crate) fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// Una línea quebrada de punta redonda.
pub(crate) fn line(ctx: &CanvasRenderingContext2d, points: &[(f32, f32)], width: f64, color: &str) {
    ctx.begin_path();
    for (index, point) in points.iter().enumerate() {
        let (x, y) = (f64::from(point.0), f64::from(point.1));
        if index == 0 {
            ctx.move_to(x, y);
        } else {
            ctx.line_to(x, y);
        }
    }
    ctx.set_line_width(width);
    ctx.set_line_cap("round");
    ctx.set_line_join("round");
    ctx.set_stroke_style_str(color);
    ctx.stroke();
}

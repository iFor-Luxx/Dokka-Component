//! Piezas comunes: la ✕, las líneas sueltas y los textos.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_search_field::search_clear;
use dokka_web_canvas::{paint_panel, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

pub(crate) fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

pub(crate) fn clear(
    ctx: &CanvasRenderingContext2d,
    field: Rect,
    query: &str,
) -> Result<(), JsValue> {
    if let Some(clear) = search_clear(field, query) {
        paint_panel(ctx, &clear.circle)?;
        paint_text(ctx, &clear.cross)?;
    }
    Ok(())
}

pub(crate) fn block(
    ctx: &CanvasRenderingContext2d,
    bounds: Rect,
    radius: f32,
    tint: Color,
) -> Result<(), JsValue> {
    paint_panel(
        ctx,
        &Panel {
            bounds,
            corner_radius: radius,
            border_width: 0.0,
            tint,
            border: tint,
        },
    )
}

pub(crate) fn words(
    ctx: &CanvasRenderingContext2d,
    content: &str,
    at: (f32, f32),
    size: f32,
    color: Color,
) -> Result<(), JsValue> {
    paint_text(
        ctx,
        &Text {
            x: at.0,
            center_y: at.1,
            content: content.to_owned(),
            size,
            is_bold: false,
            color,
            align: TextAlign::Left,
        },
    )
}

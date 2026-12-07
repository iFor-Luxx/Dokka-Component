use dokka_scene::{Divider, Dot, TextCursor};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::css_color::css_color;
use crate::paint_text::set_font;

/// Punto redondo (los de `page_dots`).
pub fn paint_dot(ctx: &CanvasRenderingContext2d, dot: &Dot) -> Result<(), JsValue> {
    let radius = f64::from(dot.diameter) / 2.0;
    ctx.begin_path();
    ctx.arc(
        f64::from(dot.x) + radius,
        f64::from(dot.y) + radius,
        radius,
        0.0,
        std::f64::consts::TAU,
    )?;
    ctx.set_fill_style_str(&css_color(dot.color));
    ctx.fill();
    Ok(())
}

/// Línea divisoria: un rectángulo plano del color dado.
pub fn paint_divider(ctx: &CanvasRenderingContext2d, divider: &Divider) {
    let b = divider.bounds;
    ctx.set_fill_style_str(&css_color(divider.color));
    ctx.fill_rect(
        f64::from(b.x),
        f64::from(b.y),
        f64::from(b.width),
        f64::from(b.height),
    );
}

/// Cursor de texto: se mide el contenido con su mismo estilo y se coloca
/// justo detrás, sin salirse del límite, como `CursorLayer` en Windows.
pub fn paint_cursor(ctx: &CanvasRenderingContext2d, cursor: &TextCursor) -> Result<(), JsValue> {
    if !cursor.visible {
        return Ok(());
    }
    set_font(ctx, cursor.size, cursor.is_bold);
    let measured = ctx.measure_text(&cursor.content)?.width() as f32;
    let limit = (cursor.max_x - cursor.width).max(cursor.text_x);
    let x = (cursor.text_x + measured + cursor.gap)
        .min(limit)
        .max(cursor.text_x);
    ctx.set_fill_style_str(&css_color(cursor.color));
    ctx.fill_rect(
        f64::from(x),
        f64::from(cursor.center_y - cursor.height / 2.0),
        f64::from(cursor.width),
        f64::from(cursor.height),
    );
    Ok(())
}

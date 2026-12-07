use dokka_scene::{Text, TextAlign};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::css_color::css_color;

/// Fuente de Dokka en Windows; en otros sistemas cae a la del sistema.
const FONT_STACK: &str = "\"Segoe UI\", system-ui, sans-serif";

/// Fija la fuente de texto con el tamaño y peso dados.
pub(crate) fn set_font(ctx: &CanvasRenderingContext2d, size: f32, is_bold: bool) {
    let weight = if is_bold { "600 " } else { "" };
    ctx.set_font(&format!("{weight}{size}px {FONT_STACK}"));
    ctx.set_text_baseline("middle");
    ctx.set_text_align("left");
}

/// Pinta un texto de una línea, centrado en vertical sobre `center_y`.
pub fn paint_text(ctx: &CanvasRenderingContext2d, text: &Text) -> Result<(), JsValue> {
    set_font(ctx, text.size, text.is_bold);
    ctx.set_text_align(match text.align {
        TextAlign::Left => "left",
        TextAlign::Center => "center",
        TextAlign::Right => "right",
    });
    ctx.set_fill_style_str(&css_color(text.color));
    ctx.fill_text(&text.content, f64::from(text.x), f64::from(text.center_y))
}

/// Como `paint_text`, pero lo que queda centrado en `center_y` es la altura de
/// las mayúsculas y las cifras, como hace Apple, no la caja de la letra.
pub fn paint_text_optical(ctx: &CanvasRenderingContext2d, text: &Text) -> Result<(), JsValue> {
    let mut moved = text.clone();
    moved.center_y += optical_shift(ctx, text.size, text.is_bold)?;
    paint_text(ctx, &moved)
}

/// Cuánto hay que bajar un texto para centrar sus cifras.
fn optical_shift(ctx: &CanvasRenderingContext2d, size: f32, is_bold: bool) -> Result<f32, JsValue> {
    set_font(ctx, size, is_bold);
    let digit = ctx.measure_text("0")?;
    let above = digit.actual_bounding_box_ascent();
    let below = digit.actual_bounding_box_descent();
    Ok(((above - below) / 2.0) as f32)
}

/// Como `paint_text`, con las letras reducidas en alto a `squash` (de 0 a 1)
/// sin moverse de su centro.
pub fn paint_text_squashed(
    ctx: &CanvasRenderingContext2d,
    text: &Text,
    squash: f32,
) -> Result<(), JsValue> {
    let middle = f64::from(text.center_y);
    ctx.save();
    let painted = ctx
        .translate(0.0, middle)
        .and_then(|()| ctx.scale(1.0, f64::from(squash)))
        .and_then(|()| ctx.translate(0.0, -middle))
        .and_then(|()| paint_text_optical(ctx, text));
    ctx.restore();
    painted
}

/// Ancho que ocupará un texto, para colocar algo justo detrás.
pub fn text_width(
    ctx: &CanvasRenderingContext2d,
    content: &str,
    size: f32,
    is_bold: bool,
) -> Result<f32, JsValue> {
    set_font(ctx, size, is_bold);
    Ok(ctx.measure_text(content)?.width() as f32)
}

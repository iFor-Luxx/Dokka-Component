use dokka_scene::Rect;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Traza el contorno de un rectángulo redondeado. El radio nunca pasa de la
/// mitad del lado menor, como una cápsula cuando vale la mitad del alto.
pub(crate) fn trace_rounded_rect(
    ctx: &CanvasRenderingContext2d,
    rect: Rect,
    radius: f32,
) -> Result<(), JsValue> {
    ctx.begin_path();
    add_rounded_rect(ctx, rect, radius)
}

/// Añade el contorno al camino actual, sin empezar uno nuevo.
pub(crate) fn add_rounded_rect(
    ctx: &CanvasRenderingContext2d,
    rect: Rect,
    radius: f32,
) -> Result<(), JsValue> {
    let (x, y, w, h) = (
        f64::from(rect.x),
        f64::from(rect.y),
        f64::from(rect.width),
        f64::from(rect.height),
    );
    let r = f64::from(radius).clamp(0.0, (w / 2.0).min(h / 2.0).max(0.0));

    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    ctx.arc_to(x + w, y, x + w, y + r, r)?;
    ctx.line_to(x + w, y + h - r);
    ctx.arc_to(x + w, y + h, x + w - r, y + h, r)?;
    ctx.line_to(x + r, y + h);
    ctx.arc_to(x, y + h, x, y + h - r, r)?;
    ctx.line_to(x, y + r);
    ctx.arc_to(x, y, x + r, y, r)?;
    ctx.close_path();
    Ok(())
}

/// Recorta lo que se pinte después a un rectángulo redondeado. Va entre
/// `save` y `restore`.
pub fn clip_rounded(
    ctx: &CanvasRenderingContext2d,
    rect: Rect,
    radius: f32,
) -> Result<(), JsValue> {
    trace_rounded_rect(ctx, rect, radius)?;
    ctx.clip();
    Ok(())
}

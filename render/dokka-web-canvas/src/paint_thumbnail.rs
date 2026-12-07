use dokka_scene::{Rect, Thumbnail};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::rounded_rect::trace_rounded_rect;

/// Marcador de una miniatura de ventana. En Windows la captura la da el
/// sistema; en el navegador no existe, así que se pinta una ventana de muestra:
/// fondo claro, franja de título y sus tres botones.
pub fn paint_thumbnail(
    ctx: &CanvasRenderingContext2d,
    thumbnail: &Thumbnail,
) -> Result<(), JsValue> {
    let bounds: Rect = thumbnail.bounds;
    let radius = bounds.width.min(bounds.height) * 0.1;
    trace_rounded_rect(ctx, bounds, radius)?;
    ctx.set_fill_style_str("rgba(246, 246, 248, 0.96)");
    ctx.fill();
    ctx.set_line_width(1.0);
    ctx.set_stroke_style_str("rgba(0, 0, 0, 0.18)");
    ctx.stroke();
    let title = bounds.height * 0.18;
    ctx.save();
    ctx.clip();
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.08)");
    ctx.fill_rect(
        f64::from(bounds.x),
        f64::from(bounds.y),
        f64::from(bounds.width),
        f64::from(title),
    );
    ctx.restore();
    let dot = f64::from(title * 0.22);
    for (index, color) in ["#ff5f57", "#febc2e", "#28c840"].into_iter().enumerate() {
        ctx.begin_path();
        ctx.arc(
            f64::from(bounds.x + radius) + index as f64 * dot * 3.0,
            f64::from(bounds.y + title / 2.0),
            dot,
            0.0,
            std::f64::consts::TAU,
        )?;
        ctx.set_fill_style_str(color);
        ctx.fill();
    }
    Ok(())
}

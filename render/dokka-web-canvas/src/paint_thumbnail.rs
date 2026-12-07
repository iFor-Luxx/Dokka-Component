use dokka_scene::{Rect, Thumbnail};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::rounded_rect::trace_rounded_rect;

/// Marcador de una miniatura de ventana. En Windows la captura la da el
/// sistema (DWM); en el navegador no existe, así que se pinta un panel liso.
pub fn paint_thumbnail(
    ctx: &CanvasRenderingContext2d,
    thumbnail: &Thumbnail,
) -> Result<(), JsValue> {
    let bounds: Rect = thumbnail.bounds;
    trace_rounded_rect(ctx, bounds, thumbnail.reserved_corner)?;
    ctx.set_fill_style_str("rgba(128, 128, 140, 0.35)");
    ctx.fill();
    Ok(())
}

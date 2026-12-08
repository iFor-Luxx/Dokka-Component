use dokka_scene::{Rect, Thumbnail};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::rounded_rect::trace_rounded_rect;

/// Marcador de una miniatura de ventana. En Windows la captura la da el
/// sistema; en el navegador no existe, así que se pinta una ventana de muestra,
/// lisa y con unas líneas de contenido, sin botones.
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
    // Contenido de muestra: en Windows aquí va la imagen real de la ventana.
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.09)");
    for (index, part) in [0.45_f32, 0.8, 0.68, 0.74].into_iter().enumerate() {
        let line = Rect {
            x: bounds.x + bounds.width * 0.1,
            y: bounds.y + bounds.height * (0.14 + index as f32 * 0.13),
            width: bounds.width * 0.8 * part,
            height: bounds.height * 0.055,
        };
        trace_rounded_rect(ctx, line, line.height / 2.0)?;
        ctx.fill();
    }
    Ok(())
}

use dokka_scene::{Panel, Rect};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::css_color::css_color;
use crate::rounded_rect::trace_rounded_rect;

/// Pinta un panel: relleno con su tinte y, si tiene, un borde fino por dentro.
pub fn paint_panel(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    trace_rounded_rect(ctx, panel.bounds, panel.corner_radius)?;
    ctx.set_fill_style_str(&css_color(panel.tint));
    ctx.fill();

    if panel.border_width > 0.0 {
        let half = panel.border_width / 2.0;
        let inset = Rect {
            x: panel.bounds.x + half,
            y: panel.bounds.y + half,
            width: panel.bounds.width - panel.border_width,
            height: panel.bounds.height - panel.border_width,
        };
        trace_rounded_rect(ctx, inset, panel.corner_radius - half)?;
        ctx.set_line_width(f64::from(panel.border_width));
        ctx.set_stroke_style_str(&css_color(panel.border));
        ctx.stroke();
    }
    Ok(())
}

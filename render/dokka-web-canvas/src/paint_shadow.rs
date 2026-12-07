use dokka_scene::{Panel, Rect, Shadow};
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule};

use crate::css_color::css_color;
use crate::device_scale::device_scale;
use crate::rounded_rect::{add_rounded_rect, trace_rounded_rect};

/// Lo bastante lejos como para que el relleno quede fuera del lienzo y solo
/// se vea la sombra, que se trae de vuelta con su desplazamiento.
const FAR: f64 = 20_000.0;

/// Sombra bajo un panel, con su forma redondeada y sin oscurecer por dentro:
/// como en Windows, solo se ve el anillo de fuera.
pub fn paint_shadow(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    shadow: &Shadow,
) -> Result<(), JsValue> {
    let scale = device_scale(ctx);
    let margin = shadow.blur + shadow.offset.0.abs().max(shadow.offset.1.abs());
    let outer = Rect {
        x: panel.bounds.x - margin * 2.0,
        y: panel.bounds.y - margin * 2.0,
        width: panel.bounds.width + margin * 4.0,
        height: panel.bounds.height + margin * 4.0,
    };
    ctx.save();
    ctx.begin_path();
    add_rounded_rect(ctx, outer, 0.0)?;
    add_rounded_rect(ctx, panel.bounds, panel.corner_radius)?;
    ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);

    ctx.set_shadow_color(&css_color(shadow.color));
    ctx.set_shadow_blur(f64::from(shadow.blur) * scale);
    ctx.set_shadow_offset_x((FAR + f64::from(shadow.offset.0)) * scale);
    ctx.set_shadow_offset_y(f64::from(shadow.offset.1) * scale);
    let shifted = Rect {
        x: panel.bounds.x - FAR as f32,
        ..panel.bounds
    };
    trace_rounded_rect(ctx, shifted, panel.corner_radius)?;
    ctx.set_fill_style_str("#000");
    ctx.fill();
    ctx.restore();
    Ok(())
}

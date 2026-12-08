//! Pinta el bulto y la barra.

use dokka_volume_hud::EdgeHud;
use dokka_web_canvas::{clip_rounded, css_color, paint_icon, paint_panel};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

fn trace(ctx: &CanvasRenderingContext2d, outlines: &[Vec<(f32, f32)>]) {
    ctx.begin_path();
    for outline in outlines {
        for (index, &(x, y)) in outline.iter().enumerate() {
            if index == 0 {
                ctx.move_to(f64::from(x), f64::from(y));
            } else {
                ctx.line_to(f64::from(x), f64::from(y));
            }
        }
        ctx.close_path();
    }
}

fn inside(ctx: &CanvasRenderingContext2d, volume: &EdgeHud) -> Result<(), JsValue> {
    paint_panel(ctx, &volume.track)?;
    clip_rounded(ctx, volume.track.bounds, volume.track.corner_radius)?;
    let fill = volume.fill;
    ctx.set_fill_style_str(&css_color(volume.fill_color));
    ctx.fill_rect(
        f64::from(fill.x),
        f64::from(fill.y),
        f64::from(fill.width),
        f64::from(fill.height),
    );
    paint_icon(ctx, &volume.icon)
}

pub(crate) fn paint(ctx: &CanvasRenderingContext2d, volume: &EdgeHud) -> Result<(), JsValue> {
    trace(ctx, &volume.outline);
    ctx.set_fill_style_str(&css_color(volume.body));
    ctx.fill();
    ctx.save();
    trace(ctx, &volume.outline);
    ctx.clip();
    let painted = inside(ctx, volume);
    ctx.restore();
    painted
}

//! Bloque esmerilado pegado a un borde de la pantalla: desenfoque fuerte y
//! parejo, con su tinte.

use dokka_scene::Panel;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::device_scale::device_scale;
use crate::paint_panel::paint_panel;

/// Desenfoca lo ya pintado bajo `panel` con radio `radius` y le pone su tinte.
pub fn paint_frost(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    radius: f32,
) -> Result<(), JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let scale = device_scale(ctx);
    let (tx, ty) = ctx.get_transform().map_or((0.0, 0.0), |m| (m.e(), m.f()));
    let b = panel.bounds;
    let (x, y) = (tx + f64::from(b.x) * scale, ty + f64::from(b.y) * scale);
    let (w, h) = (f64::from(b.width) * scale, f64::from(b.height) * scale);
    let reach = f64::from(radius) * scale * 2.0;

    ctx.save();
    ctx.reset_transform()?;
    ctx.begin_path();
    ctx.rect(x, y, w, h);
    ctx.clip();
    ctx.set_filter(&format!("blur({}px)", f64::from(radius) * scale));
    // Se coloca algo más grande que el bloque: así el borde desvaído del
    // desenfoque queda fuera y no se transparenta lo nítido de debajo.
    let drawn = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &canvas,
        x,
        y,
        w,
        h + reach,
        x - reach,
        y - reach,
        w + reach * 2.0,
        h + reach * 3.0,
    );
    ctx.restore();
    drawn?;
    paint_panel(ctx, panel)
}

use dokka_scene::Panel;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::device_scale::device_scale;
use crate::material::{material, tinted};
use crate::paint_panel::paint_panel;
use crate::rounded_rect::trace_rounded_rect;

/// Cristal: el fondo ya pintado se desenfoca dentro de la forma del panel y
/// encima va el tinte con su borde, igual que `PanelLayer::add`.
pub fn paint_glass(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    let panel = &tinted(panel);
    blur_backdrop(ctx, panel)?;
    paint_panel(ctx, panel)
}

/// Solo el desenfoque del fondo, sin tinte (lo usan las tejas, que pintan el suyo).
pub(crate) fn blur_backdrop(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let scale = device_scale(ctx);
    let b = panel.bounds;
    if b.width <= 0.0 || b.height <= 0.0 {
        return Ok(());
    }
    // Origen del lienzo en píxeles de dispositivo, incluida la traslación actual.
    let (tx, ty) = ctx.get_transform().map_or((0.0, 0.0), |m| (m.e(), m.f()));
    let (sx, sy) = (tx + f64::from(b.x) * scale, ty + f64::from(b.y) * scale);
    let (sw, sh) = (f64::from(b.width) * scale, f64::from(b.height) * scale);

    ctx.save();
    trace_rounded_rect(ctx, b, panel.corner_radius)?;
    ctx.clip();
    ctx.set_filter(&format!("blur({}px)", material().blur * scale));
    // Se dibuja sin la transformación: el origen y el destino van en píxeles de dispositivo.
    ctx.reset_transform()?;
    ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &canvas, sx, sy, sw, sh, sx, sy, sw, sh,
    )?;
    ctx.restore();
    Ok(())
}

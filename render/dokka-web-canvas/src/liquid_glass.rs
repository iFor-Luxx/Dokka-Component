//! El Liquid Glass por capas de las hojas y los calendarios: lo de detrás desenfocado y avivado,
//! la luz curvada en el borde, un tinte a medias, los filos y la sombra. Claro u oscuro según `dark`.

use crate::lens::lens;
use crate::paint_shadow::paint_shadow;
use dokka_scene::{Color, Panel, Shadow};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 80),
    blur: 44.0,
    offset: (0.0, 18.0),
};
/// Desenfoque de lo que se ve a través de una hoja o un calendario.
const BLUR: f64 = 7.0;

/// Traza el panel metido `inset` píxeles hacia dentro.
pub(crate) fn trace(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    inset: f64,
) -> Result<(), JsValue> {
    let b = panel.bounds;
    let (left, top) = (f64::from(b.x) + inset, f64::from(b.y) + inset);
    let right = f64::from(b.x + b.width) - inset;
    let bottom = f64::from(b.y + b.height) - inset;
    let radius = (f64::from(panel.corner_radius) - inset).max(0.0);
    ctx.move_to(left + radius, top);
    ctx.arc_to(right, top, right, bottom, radius)?;
    ctx.arc_to(right, bottom, left, bottom, radius)?;
    ctx.arc_to(left, bottom, left, top, radius)?;
    ctx.arc_to(left, top, right, top, radius)?;
    ctx.close_path();
    Ok(())
}

/// El tinte y los filos.
fn surface(ctx: &CanvasRenderingContext2d, panel: &Panel, dark: bool) -> Result<(), JsValue> {
    let b = panel.bounds;
    let (left, top) = (f64::from(b.x), f64::from(b.y));
    let (right, bottom) = (left + f64::from(b.width), top + f64::from(b.height));
    let tone = |alpha: f64| {
        if dark {
            format!("rgba(34, 34, 40, {alpha})")
        } else {
            format!("rgba(250, 250, 253, {alpha})")
        }
    };
    let white = |alpha: f64| format!("rgba(255, 255, 255, {alpha})");

    // Más denso en medio, donde va el texto; más claro de ver hacia los bordes.
    let body = ctx.create_linear_gradient(left, top, left, bottom);
    let denser = if dark { 0.08 } else { 0.0 };
    for (stop, alpha) in [(0.0, 0.64), (0.3, 0.7), (0.75, 0.66), (1.0, 0.56)] {
        body.add_color_stop(stop, &tone(alpha + denser))?;
    }
    ctx.begin_path();
    trace(ctx, panel, 0.0)?;
    ctx.set_fill_style_canvas_gradient(&body);
    ctx.fill();

    // El hilo de fuera, que la separa del fondo.
    ctx.begin_path();
    trace(ctx, panel, 0.5)?;
    ctx.set_line_width(1.0);
    ctx.set_stroke_style_str(if dark {
        "rgba(0, 0, 0, 0.55)"
    } else {
        "rgba(0, 0, 0, 0.16)"
    });
    ctx.stroke();

    // El filo de luz: arriba a la izquierda y abajo a la derecha.
    let strength = if dark { 0.45 } else { 1.0 };
    let shine = ctx.create_linear_gradient(left, top, right, bottom);
    for (stop, alpha) in [(0.0, 0.95), (0.3, 0.3), (0.5, 0.1), (0.7, 0.3), (1.0, 0.9)] {
        shine.add_color_stop(stop, &white(alpha * strength))?;
    }
    ctx.begin_path();
    trace(ctx, panel, 1.7)?;
    ctx.set_line_width(1.5);
    ctx.set_stroke_style_canvas_gradient(&shine);
    ctx.stroke();
    Ok(())
}

/// Pinta `panel` como cristal líquido (su tinte y borde se ignoran: el material es este) y, después,
/// su sombra.
pub fn paint_liquid_glass(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    dark: bool,
) -> Result<(), JsValue> {
    ctx.save();
    let painted = lens(ctx, panel, BLUR).and_then(|()| surface(ctx, panel, dark));
    ctx.restore();
    // La sombra va después: así la lente no la copia dentro.
    painted.and_then(|()| paint_shadow(ctx, panel, &SHADOW))
}

//! El cristal de la barra lateral, por capas: lo de detrás desenfocado y avivado, la
//! luz curvada en el borde, un tinte a medias, los filos y la sombra. Parte del
//! de `page_dots`.

use dokka_scene::{Color, Panel, Rect, Shadow};
use dokka_web_canvas::paint_shadow;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, HtmlCanvasElement};

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 80),
    blur: 44.0,
    offset: (0.0, 18.0),
};
/// Desenfoque de lo que se ve a través.
const BLUR: f64 = 20.0;
/// Anillos en que se reparte la curvatura y cuánto mide cada uno.
const RINGS: usize = 14;
const RING: f64 = 1.2;
/// Lo que se desvía la luz justo en el borde.
const BEND: f64 = 22.0;
/// Margen que se copia alrededor: lo que usa la curva y lo que gasta el desenfoque.
const MARGIN: f64 = BEND + BLUR * 2.0;

/// Traza el panel metido `inset` píxeles hacia dentro. Las esquinas de la
/// izquierda miden `corner`: pegado al borde siguen la curva de la ventana.
fn trace(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    corner: f32,
    inset: f64,
) -> Result<(), JsValue> {
    let b = panel.bounds;
    let (left, top) = (f64::from(b.x) + inset, f64::from(b.y) + inset);
    let right = f64::from(b.x + b.width) - inset;
    let bottom = f64::from(b.y + b.height) - inset;
    let radius = (f64::from(panel.corner_radius) - inset).max(0.0);
    let near = (f64::from(corner) - inset).max(0.0);
    ctx.move_to(left + near, top);
    ctx.arc_to(right, top, right, bottom, radius)?;
    ctx.arc_to(right, bottom, left, bottom, radius)?;
    ctx.arc_to(left, bottom, left, top, near)?;
    ctx.arc_to(left, top, right, top, near)?;
    ctx.close_path();
    Ok(())
}

/// Lo de detrás del panel y su margen, desenfocado una sola vez.
fn frost(
    source: &HtmlCanvasElement,
    b: Rect,
    now: (f64, f64, f64),
) -> Result<HtmlCanvasElement, JsValue> {
    let (scale, tx, ty) = now;
    let width = (f64::from(b.width) + MARGIN * 2.0) * scale;
    let height = (f64::from(b.height) + MARGIN * 2.0) * scale;
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("no hay documento"))?;
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.unchecked_into();
    canvas.set_width(width.max(1.0) as u32);
    canvas.set_height(height.max(1.0) as u32);
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("sin contexto 2d"))?
        .unchecked_into();
    ctx.set_filter(&format!("blur({}px) saturate(1.45)", BLUR * scale));
    let x = tx + (f64::from(b.x) - MARGIN) * scale;
    let y = ty + (f64::from(b.y) - MARGIN) * scale;
    ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        source, x, y, width, height, 0.0, 0.0, width, height,
    )?;
    Ok(canvas)
}

/// Lo desenfocado dentro del panel, estirado cerca del borde como una lente.
fn bend(ctx: &CanvasRenderingContext2d, panel: &Panel, corner: f32) -> Result<(), JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let b = panel.bounds;
    let now = ctx.get_transform()?;
    let (scale, tx, ty) = (now.a(), now.e(), now.f());
    let behind = frost(&canvas.unchecked_into(), b, (scale, tx, ty))?;
    let (w, h) = (f64::from(b.width), f64::from(b.height));
    for ring in (0..=RINGS).rev() {
        let near = 1.0 - ring as f64 / RINGS as f64;
        let out = BEND * near * near;
        ctx.save();
        ctx.begin_path();
        let traced = trace(ctx, panel, corner, ring as f64 * RING).and_then(|()| {
            // El último trozo es el centro entero; los demás, solo su anillo.
            if ring < RINGS {
                trace(ctx, panel, corner, (ring + 1) as f64 * RING)?;
            }
            Ok(())
        });
        ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
        let drawn = traced.and_then(|()| {
            ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                &behind,
                (MARGIN - out) * scale,
                (MARGIN - out) * scale,
                (w + out * 2.0) * scale,
                (h + out * 2.0) * scale,
                f64::from(b.x),
                f64::from(b.y),
                w,
                h,
            )
        });
        ctx.restore();
        drawn?;
    }
    Ok(())
}

/// El tinte y los filos.
fn surface(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    corner: f32,
    dark: bool,
) -> Result<(), JsValue> {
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
    trace(ctx, panel, corner, 0.0)?;
    ctx.set_fill_style_canvas_gradient(&body);
    ctx.fill();

    // El hilo de fuera, que la separa del fondo.
    ctx.begin_path();
    trace(ctx, panel, corner, 0.5)?;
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
    trace(ctx, panel, corner, 1.7)?;
    ctx.set_line_width(1.5);
    ctx.set_stroke_style_canvas_gradient(&shine);
    ctx.stroke();
    Ok(())
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    corner: f32,
    dark: bool,
) -> Result<(), JsValue> {
    ctx.save();
    let painted = bend(ctx, panel, corner).and_then(|()| surface(ctx, panel, corner, dark));
    ctx.restore();
    // La sombra va después: así la lente no la copia dentro.
    painted.and_then(|()| paint_shadow(ctx, panel, &SHADOW))
}

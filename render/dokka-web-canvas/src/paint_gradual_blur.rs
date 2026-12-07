use dokka_scene::{BlurEdge, GradualBlur, Rect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::css_color::css_color;
use crate::device_scale::device_scale;

/// Por debajo de esta intensidad no se dibuja (igual que en Windows).
const ACTIVE_MIN: f32 = 0.01;
/// Paradas del lavado: suficientes para que la curva no marque bandas.
const WASH_STOPS: u8 = 8;

/// Desenfoque acumulado a una fracción `t` del camino hacia el borde.
fn level(max: f32, t: f32) -> f32 {
    max * ((4.0 * t).exp2() - 1.0) / 15.0
}

/// Radio de una capa: lo que falta para llegar a su nivel (los gaussianos se
/// suman en cuadratura). Misma fórmula que `gradual_blur_layer.rs`.
fn layer_radius(max: f32, index: u8, count: u8) -> f32 {
    let from = level(max, f32::from(index) / f32::from(count));
    let to = level(max, f32::from(index + 1) / f32::from(count));
    (to * to - from * from).max(0.0).sqrt()
}

/// Desenfoque progresivo en un borde: capas apiladas cada vez más cortas, cada
/// una desenfoca lo ya pintado, y encima un lavado del color de fondo que sube
/// en curva suave hacia el borde.
pub fn paint_gradual_blur(
    ctx: &CanvasRenderingContext2d,
    blur: &GradualBlur,
) -> Result<(), JsValue> {
    let bounds = blur.bounds;
    if blur.strength <= ACTIVE_MIN || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return Ok(());
    }
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let scale = device_scale(ctx);
    let (tx, ty) = ctx.get_transform().map_or((0.0, 0.0), |m| (m.e(), m.f()));
    let count = blur.layers.max(1);

    ctx.save();
    ctx.set_global_alpha(ctx.global_alpha() * f64::from(blur.strength));
    for index in 0..count {
        let remaining = usize::from(count - index);
        let part = bounds.height * remaining as f32 / f32::from(count);
        let top = match blur.edge {
            BlurEdge::Top => bounds.y,
            BlurEdge::Bottom => bounds.y + bounds.height - part,
        };
        let strip = Rect {
            x: bounds.x,
            y: top,
            width: bounds.width,
            height: part,
        };
        let radius = f64::from(layer_radius(blur.blur_radius, index, count));
        blur_strip(ctx, &canvas, strip, radius, scale, (tx, ty))?;
    }
    paint_wash(ctx, blur)?;
    ctx.restore();
    Ok(())
}

/// Desenfoca lo que ya hay pintado dentro de `strip`. Se toma un trozo más
/// grande que la franja para que el borde no se oscurezca (borde duro).
fn blur_strip(
    ctx: &CanvasRenderingContext2d,
    canvas: &HtmlCanvasElement,
    strip: Rect,
    radius: f64,
    scale: f64,
    (tx, ty): (f64, f64),
) -> Result<(), JsValue> {
    let (x, y) = (f64::from(strip.x), f64::from(strip.y));
    let (w, h) = (f64::from(strip.width), f64::from(strip.height));
    let reach = radius * 3.0;
    ctx.save();
    ctx.begin_path();
    ctx.rect(x, y, w, h);
    ctx.clip();
    ctx.set_filter(&format!("blur({}px)", radius * scale));
    ctx.reset_transform()?;
    let (sx, sy) = (tx + (x - reach) * scale, ty + (y - reach) * scale);
    let (sw, sh) = ((w + reach * 2.0) * scale, (h + reach * 2.0) * scale);
    ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        canvas, sx, sy, sw, sh, sx, sy, sw, sh,
    )?;
    ctx.restore();
    Ok(())
}

/// Lavado del color de fondo: transparente en el lado interior y con todo su
/// alfa en el borde, en curva suave (`smootherstep`).
fn paint_wash(ctx: &CanvasRenderingContext2d, blur: &GradualBlur) -> Result<(), JsValue> {
    let b = blur.bounds;
    let (x, y, w, h) = (
        f64::from(b.x),
        f64::from(b.y),
        f64::from(b.width),
        f64::from(b.height),
    );
    let (edge_y, inner_y) = match blur.edge {
        BlurEdge::Top => (y, y + h),
        BlurEdge::Bottom => (y + h, y),
    };
    let gradient = ctx.create_linear_gradient(x, inner_y, x, edge_y);
    for step in 0..=WASH_STOPS {
        let t = f32::from(step) / f32::from(WASH_STOPS);
        let smooth = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let mut color = blur.tint;
        color.alpha = (f32::from(blur.tint.alpha) * smooth).round() as u8;
        gradient.add_color_stop(t, &css_color(color))?;
    }
    ctx.set_fill_style_canvas_gradient(&gradient);
    ctx.fill_rect(x, y, w, h);
    Ok(())
}

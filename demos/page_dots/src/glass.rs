//! La cápsula de cristal líquido, copiada capa por capa de la de la app Tiempo:
//! curva el fondo en el borde, lleva un hilo oscuro (más en las puntas), un
//! filo blanco por dentro, un resplandor abajo y una sombra suave.

use dokka_scene::{Color, Panel, Rect, Shadow};
use dokka_web_canvas::paint_shadow;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, HtmlCanvasElement};

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 38),
    blur: 20.0,
    offset: (0.0, 6.0),
};
/// Anillos en que se reparte la curvatura y cuánto mide cada uno.
const RINGS: usize = 16;
const RING: f64 = 1.0;
/// Lo que se desvía la luz justo en el borde.
const BEND: f64 = 14.0;

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    bounds: Rect,
    dark: bool,
) -> Result<(), JsValue> {
    let panel = Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 0.0,
        tint: Color::rgba(0, 0, 0, 0),
        border: Color::rgba(0, 0, 0, 0),
    };
    ctx.save();
    let painted = bend(ctx, bounds).and_then(|()| surface(ctx, bounds, dark));
    ctx.restore();
    // La sombra va después: así la lente no la copia dentro.
    painted.and_then(|()| paint_shadow(ctx, &panel, &SHADOW))
}

/// Traza la cápsula metida `inset` píxeles hacia dentro.
fn trace(ctx: &CanvasRenderingContext2d, b: Rect, inset: f64) -> Result<(), JsValue> {
    let (x, y) = (f64::from(b.x) + inset, f64::from(b.y) + inset);
    let (w, h) = (
        f64::from(b.width) - inset * 2.0,
        f64::from(b.height) - inset * 2.0,
    );
    let r = h / 2.0;
    let quarter = std::f64::consts::FRAC_PI_2;
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    ctx.arc(x + w - r, y + r, r, -quarter, quarter)?;
    ctx.line_to(x + r, y + h);
    ctx.arc(x + r, y + r, r, quarter, quarter * 3.0)?;
    ctx.close_path();
    Ok(())
}

/// Redibuja el fondo dentro de la cápsula estirándolo cerca del borde, como
/// una lente. De dentro hacia fuera, para copiar siempre fondo sin tocar.
fn bend(ctx: &CanvasRenderingContext2d, b: Rect) -> Result<(), JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let now = ctx.get_transform()?;
    let (scale, tx, ty) = (now.a(), now.e(), now.f());
    // La zona de la cápsula en píxeles reales del lienzo.
    let (x, y) = (tx + f64::from(b.x) * scale, ty + f64::from(b.y) * scale);
    let (w, h) = (f64::from(b.width) * scale, f64::from(b.height) * scale);
    for ring in (0..=RINGS).rev() {
        let near = 1.0 - ring as f64 / RINGS as f64;
        let out = BEND * near * near * scale;
        ctx.save();
        ctx.begin_path();
        let traced = trace(ctx, b, ring as f64 * RING).and_then(|()| {
            // El último trozo es el centro entero; los demás, solo su anillo.
            if ring < RINGS {
                trace(ctx, b, (ring + 1) as f64 * RING)?;
            }
            Ok(())
        });
        ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
        let drawn = traced.and_then(|()| {
            ctx.reset_transform()?;
            ctx.set_filter(&format!("blur({}px) saturate(1.12)", 1.3 * scale));
            ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                &canvas,
                x - out,
                y - out,
                w + out * 2.0,
                h + out * 2.0,
                x,
                y,
                w,
                h,
            )
        });
        ctx.restore();
        drawn?;
    }
    Ok(())
}

/// El velo, el resplandor de abajo y los dos filos.
fn surface(ctx: &CanvasRenderingContext2d, b: Rect, dark: bool) -> Result<(), JsValue> {
    let (left, top) = (f64::from(b.x), f64::from(b.y));
    let (right, bottom) = (left + f64::from(b.width), top + f64::from(b.height));
    let white = |alpha: f64| format!("rgba(255, 255, 255, {alpha})");
    let black = |alpha: f64| format!("rgba(0, 0, 0, {alpha})");
    // Cuánto se nota cada capa: en oscuro, mucho menos blanco.
    let light = if dark { 0.35 } else { 1.0 };

    let body = ctx.create_linear_gradient(left, top, left, bottom);
    for (stop, alpha) in [(0.0, 0.34), (0.25, 0.18), (0.7, 0.22), (1.0, 0.52)] {
        body.add_color_stop(stop, &white(alpha * light))?;
    }
    ctx.begin_path();
    trace(ctx, b, 0.0)?;
    ctx.set_fill_style_canvas_gradient(&body);
    ctx.fill();

    // El hilo de fuera: más oscuro en las puntas redondas.
    let end = f64::from(b.height / 2.0 / b.width);
    let thread = ctx.create_linear_gradient(left, top, right, top);
    for (stop, alpha) in [(0.0, 0.30), (end, 0.13), (1.0 - end, 0.13), (1.0, 0.30)] {
        thread.add_color_stop(stop as f32, &black(alpha))?;
    }
    ctx.begin_path();
    trace(ctx, b, 0.5)?;
    ctx.set_line_width(1.0);
    ctx.set_stroke_style_canvas_gradient(&thread);
    ctx.stroke();

    // El filo de luz por dentro: fuerte arriba y abajo, casi nada a los lados.
    let shine = ctx.create_linear_gradient(left, top, left, bottom);
    for (stop, alpha) in [(0.0, 0.95), (0.3, 0.35), (0.55, 0.12), (1.0, 0.95)] {
        shine.add_color_stop(stop, &white(alpha * if dark { 0.55 } else { 1.0 }))?;
    }
    ctx.begin_path();
    trace(ctx, b, 1.6)?;
    ctx.set_line_width(1.2);
    ctx.set_stroke_style_canvas_gradient(&shine);
    ctx.stroke();
    Ok(())
}

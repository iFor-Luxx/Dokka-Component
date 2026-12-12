//! La lente del cristal en el lienzo: lo de detrás, desenfocado y avivado, se estira por anillos
//! cerca del borde. Imita a la lente del pintor de Windows.

use std::cell::RefCell;

use dokka_scene::Panel;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, HtmlCanvasElement};

use crate::liquid_glass::trace;

/// Anillos en que se reparte la curvatura.
const RINGS: usize = 14;
/// Franja del borde que curva y desvío máximo, en píxeles lógicos.
const BEZEL: f64 = 24.0;
const BEND: f64 = 34.0;

thread_local! {
    /// Lienzo de trabajo, uno para todas las piezas.
    static SCRATCH: RefCell<Option<HtmlCanvasElement>> = const { RefCell::new(None) };
}

fn scratch() -> Result<HtmlCanvasElement, JsValue> {
    SCRATCH.with_borrow_mut(|held| {
        if let Some(canvas) = held {
            return Ok(canvas.clone());
        }
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or_else(|| JsValue::from_str("no hay documento"))?;
        let canvas: HtmlCanvasElement = document.create_element("canvas")?.unchecked_into();
        *held = Some(canvas.clone());
        Ok(canvas)
    })
}

/// Pinta dentro de `panel` lo que ya hay detrás, desenfocado `blur` píxeles y curvado en el borde.
pub(crate) fn lens(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    blur: f64,
) -> Result<(), JsValue> {
    let b = panel.bounds;
    let (w, h) = (f64::from(b.width), f64::from(b.height));
    let Some(canvas) = ctx.canvas().filter(|_| w >= 1.0 && h >= 1.0) else {
        return Ok(());
    };
    let source: HtmlCanvasElement = canvas.unchecked_into();
    let now = ctx.get_transform()?;
    let (scale, tx, ty) = (now.a(), now.e(), now.f());
    let short = w.min(h);
    let bezel = (short * 0.35).clamp(4.0, BEZEL);
    let bend = (short * 0.45).min(BEND);
    // Margen que se copia alrededor: lo que usa la curva y lo que gasta el desenfoque.
    let margin = bend + blur * 2.0;

    let behind = scratch()?;
    let width = (w + margin * 2.0) * scale;
    let height = (h + margin * 2.0) * scale;
    behind.set_width(width.max(1.0) as u32);
    behind.set_height(height.max(1.0) as u32);
    let back: CanvasRenderingContext2d = behind
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("sin contexto 2d"))?
        .unchecked_into();
    back.set_filter(&format!("blur({}px) saturate(1.45)", blur * scale));
    let x = tx + (f64::from(b.x) - margin) * scale;
    let y = ty + (f64::from(b.y) - margin) * scale;
    back.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &source, x, y, width, height, 0.0, 0.0, width, height,
    )?;

    let ring_width = bezel / RINGS as f64;
    for ring in (0..=RINGS).rev() {
        let near = 1.0 - ring as f64 / RINGS as f64;
        let out = bend * near * near;
        ctx.save();
        ctx.begin_path();
        let traced = trace(ctx, panel, ring as f64 * ring_width).and_then(|()| {
            // El último trozo es el centro entero; los demás, solo su anillo.
            if ring < RINGS {
                trace(ctx, panel, (ring + 1) as f64 * ring_width)?;
            }
            Ok(())
        });
        ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
        let drawn = traced.and_then(|()| {
            ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                &behind,
                (margin - out) * scale,
                (margin - out) * scale,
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

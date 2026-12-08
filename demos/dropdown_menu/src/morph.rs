//! El botón convirtiéndose en menú: se ilumina, se hincha como una gota y se
//! asienta, con el contenido llegando pequeño y borroso.

use dokka_liquid::Unfold;
use dokka_scene::{Color, Overlay, Panel, Rect};
use dokka_web_canvas::{clip_rounded, paint_drop, paint_overlay, paint_panel};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Tramo del recorrido en que el contenido aparece.
const CONTENT_FROM: f32 = 0.3;
const CONTENT_SPAN: f32 = 0.55;
/// Desenfoque del contenido al empezar a verse.
const BLUR: f32 = 7.0;

fn content(
    ctx: &CanvasRenderingContext2d,
    menu: &Overlay,
    (frame, radius): (Rect, f32),
    shown: f32,
) -> Result<(), JsValue> {
    clip_rounded(ctx, frame, radius)?;
    let bounds = menu.panel.bounds;
    let scale = f64::from(frame.width / bounds.width);
    let middle = |r: Rect| {
        (
            f64::from(r.x + r.width / 2.0),
            f64::from(r.y + r.height / 2.0),
        )
    };
    let (to, from) = (middle(frame), middle(bounds));
    ctx.translate(to.0, to.1)?;
    ctx.scale(scale, scale)?;
    ctx.translate(-from.0, -from.1)?;
    ctx.set_global_alpha(f64::from(shown));
    ctx.set_filter(&format!("blur({}px)", BLUR * (1.0 - shown)));
    paint_overlay(ctx, menu)
}

/// Un fotograma a medio camino. `face` pinta lo que lleva el botón, que se va.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    unfold: &Unfold,
    trigger: Rect,
    face: impl Fn() -> Result<(), JsValue>,
    mut menu: Overlay,
) -> Result<(), JsValue> {
    let progress = unfold.progress().max(0.0);
    let (frame, radius) = unfold.frame(trigger, menu.panel.bounds, menu.panel.corner_radius);
    let glass = Panel {
        bounds: frame,
        corner_radius: radius,
        ..menu.panel
    };
    paint_drop(ctx, &glass)?;
    // Se enciende al empezar y se apaga al asentarse.
    let light = (56.0 * (1.0 - progress).clamp(0.0, 1.0)) as u8;
    let glow = Color::rgba(255, 255, 255, light);
    paint_panel(
        ctx,
        &Panel {
            tint: glow,
            border: glow,
            ..glass
        },
    )?;
    if progress < CONTENT_FROM {
        ctx.save();
        ctx.set_global_alpha(f64::from(1.0 - progress / CONTENT_FROM));
        let painted = face();
        ctx.restore();
        return painted;
    }
    menu.panel.tint.alpha = 0;
    menu.panel.border.alpha = 0;
    let shown = ((progress - CONTENT_FROM) / CONTENT_SPAN).min(1.0);
    ctx.save();
    let painted = content(ctx, &menu, (frame, radius), shown);
    ctx.restore();
    painted
}

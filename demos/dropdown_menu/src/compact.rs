//! Pinta el menú compacto mientras cambia de forma, y su flexión al pulsarlo.

pub use crate::paint::{SHADOW, button, face, glass, theme};
use dokka_dropdown_menu::DropFrame;
use dokka_scene::{Overlay, Panel, Rect, Shadow};
use dokka_web_canvas::{paint_fluid, paint_overlay};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

fn clip_outline(ctx: &CanvasRenderingContext2d, outline: &[(f32, f32)]) {
    ctx.begin_path();
    for &(x, y) in outline {
        ctx.line_to(f64::from(x), f64::from(y));
    }
    ctx.close_path();
    ctx.clip();
}

/// Gira alrededor de `center`.
fn lean(ctx: &CanvasRenderingContext2d, center: (f32, f32), angle: f32) -> Result<(), JsValue> {
    let (x, y) = (f64::from(center.0), f64::from(center.1));
    ctx.translate(x, y)?;
    ctx.rotate(f64::from(angle))?;
    ctx.translate(-x, -y)
}

fn content(
    ctx: &CanvasRenderingContext2d,
    frame: &DropFrame,
    menu: &Overlay,
) -> Result<(), JsValue> {
    clip_outline(ctx, &frame.outline);
    lean(ctx, frame.center, frame.lean)?;
    let origin = frame.content_origin;
    ctx.translate(f64::from(origin.0), f64::from(origin.1))?;
    let scale = f64::from(frame.content_scale);
    ctx.scale(scale, scale)?;
    let bounds = menu.panel.bounds;
    ctx.translate(f64::from(-bounds.x), f64::from(-bounds.y))?;
    ctx.set_global_alpha(f64::from(frame.content_opacity));
    ctx.set_filter(&format!("blur({}px)", frame.content_blur));
    paint_overlay(ctx, menu)
}

/// Lo que lleva el botón, viajando con la gota. `face` lo pinta en `trigger`.
fn face_on_the_drop(
    ctx: &CanvasRenderingContext2d,
    frame: &DropFrame,
    trigger: Rect,
    face: &impl Fn() -> Result<(), JsValue>,
) -> Result<(), JsValue> {
    ctx.translate(f64::from(frame.center.0), f64::from(frame.center.1))?;
    ctx.rotate(f64::from(frame.lean))?;
    let scale = f64::from(frame.face_scale);
    ctx.scale(scale, scale)?;
    ctx.translate(
        f64::from(-trigger.x - trigger.width / 2.0),
        f64::from(-trigger.y - trigger.height / 2.0),
    )?;
    ctx.set_global_alpha(f64::from(frame.face_opacity));
    ctx.set_filter(&format!("blur({}px)", frame.face_blur));
    face()
}

/// Un fotograma a medio camino. `button` pinta el botón entero y `face`, solo lo
/// que lleva.
pub fn paint(
    ctx: &CanvasRenderingContext2d,
    frame: &DropFrame,
    trigger: Rect,
    mut menu: Overlay,
    shadow: &Shadow,
    button: impl Fn() -> Result<(), JsValue>,
    face: impl Fn() -> Result<(), JsValue>,
) -> Result<(), JsValue> {
    if frame.glass_opacity < 1.0 {
        ctx.save();
        ctx.set_global_alpha(f64::from(1.0 - frame.glass_opacity));
        let painted = button();
        ctx.restore();
        painted?;
    }
    let look = Panel {
        border_width: 1.0,
        ..menu.panel
    };
    ctx.save();
    ctx.set_global_alpha(f64::from(frame.glass_opacity));
    let painted = paint_fluid(
        ctx,
        std::slice::from_ref(&frame.outline),
        &look,
        Some(shadow),
    );
    ctx.restore();
    painted?;
    if frame.face_opacity > 0.0 {
        ctx.save();
        let painted = face_on_the_drop(ctx, frame, trigger, &face);
        ctx.restore();
        painted?;
    }
    if frame.content_opacity > 0.0 {
        menu.panel.tint.alpha = 0;
        menu.panel.border.alpha = 0;
        ctx.save();
        let painted = content(ctx, frame, &menu);
        ctx.restore();
        painted?;
    }
    Ok(())
}

/// Pulsado, el menú crece un poco y cede hacia donde se arrastra, cada vez con
/// más resistencia.
pub fn flex(
    ctx: &CanvasRenderingContext2d,
    trigger: Rect,
    (scale, x, y): (f32, f32, f32),
) -> Result<(), JsValue> {
    let pivot = (
        f64::from(trigger.x + trigger.width / 2.0),
        f64::from(trigger.y + trigger.height / 2.0),
    );
    ctx.translate(pivot.0 + f64::from(x), pivot.1 + f64::from(y))?;
    ctx.scale(f64::from(scale), f64::from(scale))?;
    ctx.translate(-pivot.0, -pivot.1)
}

/// El resaltado se desliza hacia `top`, la altura de la fila bajo el cursor
/// desde el borde del menú. `true` mientras se mueva.
pub fn glide_plate(plate: &mut Option<f32>, top: Option<f32>, seconds: f32) -> bool {
    let Some(top) = top else {
        *plate = None;
        return false;
    };
    let from = plate.unwrap_or(top);
    let next = from + (top - from) * (1.0 - (-seconds / 0.025).exp());
    *plate = Some(if (top - next).abs() < 0.2 { top } else { next });
    *plate != Some(from)
}

/// Lleva la flexión a donde toca: crecida mientras se pulsa y quieta al soltar.
/// `true` mientras se mueva.
pub fn settle_flex(flex: &mut (f32, f32, f32), pushed: bool, seconds: f32) -> bool {
    let ease = 1.0 - (-seconds / 0.04).exp();
    let before = *flex;
    let toward = |from: f32, to: f32| {
        let next = from + (to - from) * ease;
        if (to - next).abs() < 0.001 { to } else { next }
    };
    flex.0 = toward(flex.0, if pushed { 1.025 } else { 1.0 });
    if !pushed {
        flex.1 = toward(flex.1, 0.0);
        flex.2 = toward(flex.2, 0.0);
    }
    *flex != before
}

/// Lo que cede al arrastrar `pixels` desde donde se pulsó.
pub fn resistance(pixels: f32) -> f32 {
    pixels.signum() * 7.0 * (1.0 - (-pixels.abs() * 0.12 / 7.0).exp())
}

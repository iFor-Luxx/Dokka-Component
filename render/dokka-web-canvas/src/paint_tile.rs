use dokka_scene::{Color, Panel};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::css_color::css_color;
use crate::paint_glass::{blur_backdrop, blur_drop};
use crate::rounded_rect::trace_rounded_rect;

fn scaled_alpha(alpha: u8, num: u16, den: u16) -> u8 {
    ((u16::from(alpha) * num) / den).min(255) as u8
}

fn with_alpha(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

/// Pieza Liquid Glass separada (Centro de control, buscador): mismo cristal,
/// pero el borde es un filo de luz en diagonal y lleva un brillo suave arriba.
/// Los degradados salen de `tile_brushes.rs` de la app de Windows.
pub fn paint_tile(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    blur_backdrop(ctx, panel)?;
    paint_surface(ctx, panel)
}

/// Gota de cristal: como la teja, pero deja ver lo de detrás. Equivale a
/// `drop_layer.rs` de Windows.
pub fn paint_drop(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    blur_drop(ctx, panel)?;
    paint_surface(ctx, panel)
}

/// Tinte, brillo alto y filo de luz.
fn paint_surface(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    let b = panel.bounds;
    let (x, y, w, h) = (
        f64::from(b.x),
        f64::from(b.y),
        f64::from(b.width),
        f64::from(b.height),
    );
    let inset = panel.border_width / 2.0;
    let inner = dokka_scene::Rect {
        x: b.x + inset,
        y: b.y + inset,
        width: b.width - panel.border_width,
        height: b.height - panel.border_width,
    };
    let radius = (panel.corner_radius - inset).max(0.0);

    trace_rounded_rect(ctx, inner, radius)?;
    ctx.set_fill_style_str(&css_color(panel.tint));
    ctx.fill();

    // Brillo: blanco casi transparente arriba que se apaga hacia la mitad.
    let full = panel.border.alpha;
    let sheen = ctx.create_linear_gradient(x + w / 2.0, y, x + w / 2.0, y + h);
    sheen.add_color_stop(
        0.0,
        &css_color(with_alpha(panel.border, scaled_alpha(full, 1, 4))),
    )?;
    sheen.add_color_stop(0.45, &css_color(with_alpha(panel.border, 0)))?;
    sheen.add_color_stop(1.0, &css_color(with_alpha(panel.border, 0)))?;
    trace_rounded_rect(ctx, inner, radius)?;
    ctx.set_fill_style_canvas_gradient(&sheen);
    ctx.fill();

    // Filo de luz en diagonal: brilla arriba a la izquierda, se apaga y vuelve algo abajo.
    let faint = with_alpha(panel.border, scaled_alpha(full, 1, 8));
    let edge = ctx.create_linear_gradient(x, y, x + w, y + h);
    edge.add_color_stop(0.0, &css_color(panel.border))?;
    edge.add_color_stop(0.38, &css_color(faint))?;
    edge.add_color_stop(0.62, &css_color(faint))?;
    edge.add_color_stop(
        1.0,
        &css_color(with_alpha(panel.border, scaled_alpha(full, 1, 2))),
    )?;
    trace_rounded_rect(ctx, inner, radius)?;
    ctx.set_line_width(f64::from(panel.border_width));
    ctx.set_stroke_style_canvas_gradient(&edge);
    ctx.stroke();
    Ok(())
}

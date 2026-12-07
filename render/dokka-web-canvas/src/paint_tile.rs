use dokka_scene::{Color, Panel, Shadow};
use wasm_bindgen::JsValue;
use web_sys::{CanvasGradient, CanvasRenderingContext2d};

use crate::css_color::css_color;
use crate::paint_glass::{blur_backdrop, blur_drop};
use crate::paint_shadow::paint_shadow;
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

/// Lente clara: sin desenfocar, para que se vea lo que hay debajo. El hilo
/// oscuro la separa de los fondos claros.
pub fn paint_lens(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    trace_rounded_rect(ctx, panel.bounds, panel.corner_radius)?;
    ctx.set_line_width(1.5);
    let rim = Color::rgba(0, 0, 0, scaled_alpha(panel.border.alpha, 1, 5));
    ctx.set_stroke_style_str(&css_color(rim));
    ctx.stroke();
    paint_surface(ctx, panel)
}

/// Un tirador abierto en lente (`lift` de 0 a 1): su sombra y el cristal.
pub fn paint_lifted(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    lift: f32,
) -> Result<(), JsValue> {
    let shadow = Shadow {
        color: Color::rgba(0, 0, 0, (60.0 * lift.clamp(0.0, 1.0)) as u8),
        blur: 12.0,
        offset: (0.0, 5.0),
    };
    paint_shadow(ctx, panel, &shadow)?;
    paint_lens(ctx, panel)
}

/// Tinte, brillo alto y filo de luz.
fn paint_surface(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    let b = panel.bounds;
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

    trace_rounded_rect(ctx, inner, radius)?;
    ctx.set_fill_style_canvas_gradient(&sheen_gradient(ctx, panel)?);
    ctx.fill();

    trace_rounded_rect(ctx, inner, radius)?;
    ctx.set_line_width(f64::from(panel.border_width));
    ctx.set_stroke_style_canvas_gradient(&edge_gradient(ctx, panel)?);
    ctx.stroke();
    Ok(())
}

/// Brillo: blanco casi transparente arriba que se apaga hacia la mitad.
pub(crate) fn sheen_gradient(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
) -> Result<CanvasGradient, JsValue> {
    let b = panel.bounds;
    let center = f64::from(b.x + b.width / 2.0);
    let (top, bottom) = (f64::from(b.y), f64::from(b.y + b.height));
    let sheen = ctx.create_linear_gradient(center, top, center, bottom);
    sheen.add_color_stop(
        0.0,
        &css_color(with_alpha(
            panel.border,
            scaled_alpha(panel.border.alpha, 1, 4),
        )),
    )?;
    sheen.add_color_stop(0.45, &css_color(with_alpha(panel.border, 0)))?;
    sheen.add_color_stop(1.0, &css_color(with_alpha(panel.border, 0)))?;
    Ok(sheen)
}

/// Filo de luz en diagonal: brilla arriba a la izquierda, se apaga y vuelve algo abajo.
pub(crate) fn edge_gradient(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
) -> Result<CanvasGradient, JsValue> {
    let b = panel.bounds;
    let full = panel.border.alpha;
    let faint = with_alpha(panel.border, scaled_alpha(full, 1, 8));
    let edge = ctx.create_linear_gradient(
        f64::from(b.x),
        f64::from(b.y),
        f64::from(b.x + b.width),
        f64::from(b.y + b.height),
    );
    edge.add_color_stop(0.0, &css_color(panel.border))?;
    edge.add_color_stop(0.38, &css_color(faint))?;
    edge.add_color_stop(0.62, &css_color(faint))?;
    edge.add_color_stop(
        1.0,
        &css_color(with_alpha(panel.border, scaled_alpha(full, 1, 2))),
    )?;
    Ok(edge)
}

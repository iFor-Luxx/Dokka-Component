//! Escenario del consejo: una estrella de favoritos y la tarjeta que la explica.

use dokka_scene::{Color, Panel, Rect, Shadow};
use dokka_theme::Theme;
use dokka_tooltip::{Tip, tip_above, tip_close, tip_outline, tip_texts};
use dokka_web_canvas::{paint_fluid, paint_text, paint_wallpaper};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{block, line, rect};

const LINES: [&str; 2] = ["Pulsa la estrella para tener a mano", "lo que más usas."];
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 28.0,
    offset: (0.0, 10.0),
};

/// La estrella, bajo el centro.
pub(crate) fn star(size: (f32, f32)) -> Rect {
    rect(
        (size.0 / 2.0 - 18.0).round(),
        (size.1 / 2.0 + 44.0).round(),
        36.0,
        36.0,
    )
}

pub(crate) fn place(size: (f32, f32)) -> Tip {
    tip_above(star(size), LINES.len(), size.0)
}

fn paint_star(ctx: &CanvasRenderingContext2d, at: Rect, favorite: bool) {
    let (x, y) = (at.x + at.width / 2.0, at.y + at.height / 2.0);
    let points: Vec<(f32, f32)> = (0..=10)
        .map(|i| {
            let radius = if i % 2 == 0 { 15.0 } else { 6.6 };
            let angle = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
            (x + radius * angle.cos(), y + radius * angle.sin())
        })
        .collect();
    line(ctx, &points, 3.0, "#0a84ff");
    if favorite {
        ctx.set_fill_style_str("#0a84ff");
        ctx.fill();
    }
}

/// `progress` va de 0 (cerrado) a 1 (abierto): la tarjeta sale de la punta.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    size: (f32, f32),
    dark: bool,
    favorite: bool,
    progress: f32,
) -> Result<(), JsValue> {
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    let at = star(size);
    let button = Color::rgba(255, 255, 255, if dark { 40 } else { 225 });
    block(
        ctx,
        rect(at.x - 4.0, at.y - 4.0, 44.0, 44.0),
        22.0,
        button,
        None,
    )?;
    paint_star(ctx, at, favorite);
    if progress <= 0.01 {
        return Ok(());
    }
    let tip = place(size);
    let (ox, oy) = (f64::from(tip.tip.0), f64::from(tip.tip.1));
    let scale = f64::from(0.5 + 0.5 * progress);
    ctx.set_global_alpha(f64::from((progress * 1.6).min(1.0)));
    ctx.translate(ox, oy)?;
    ctx.scale(scale, scale)?;
    ctx.translate(-ox, -oy)?;
    let outline = tip_outline(tip);
    let look = Panel {
        bounds: tip.bounds,
        corner_radius: 0.0,
        border_width: 1.2,
        tint: theme.tooltip.tint,
        border: theme.tooltip.border,
    };
    paint_fluid(ctx, std::slice::from_ref(&outline), &look, Some(&SHADOW))?;
    let mut closed = outline;
    if let Some(&first) = closed.first() {
        closed.push(first);
    }
    line(ctx, &closed, 0.7, "rgba(0, 0, 0, 0.2)");
    for text in tip_texts(theme, tip.bounds, "Marca tus favoritos", &LINES) {
        paint_text(ctx, &text)?;
    }
    let close = tip_close(tip.bounds);
    let circle = Color::rgba(128, 128, 134, if dark { 90 } else { 55 });
    block(ctx, close, close.width / 2.0, circle, None)?;
    let (x, y) = (close.x + close.width / 2.0, close.y + close.height / 2.0);
    let ink = if dark { "#c8c8cc" } else { "#6c6c72" };
    line(ctx, &[(x - 3.6, y - 3.6), (x + 3.6, y + 3.6)], 1.7, ink);
    line(ctx, &[(x + 3.6, y - 3.6), (x - 3.6, y + 3.6)], 1.7, ink);
    Ok(())
}

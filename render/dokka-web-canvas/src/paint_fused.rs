//! Varias gotas de cristal fundidas en una sola: comparten fondo y tinte, y el
//! filo de luz solo recorre el contorno del conjunto.

use dokka_liquid::Neck;
use dokka_scene::{Panel, Rect, Shadow};
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule};

use crate::css_color::css_color;
use crate::device_scale::device_scale;
use crate::paint_glass::blur_clipped_drop;
use crate::paint_tile::{edge_gradient, sheen_gradient};
use crate::rounded_rect::add_rounded_rect;

/// Lo bastante lejos como para que el relleno caiga fuera del lienzo y solo se
/// vea su sombra.
const FAR: f64 = 20_000.0;

enum Piece<'a> {
    Drop(&'a Panel),
    Neck(&'a Neck),
}

impl Piece<'_> {
    /// Añade su contorno, siempre en el mismo sentido para que se sumen.
    fn trace(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        match self {
            Self::Drop(panel) => {
                let half = panel.border_width / 2.0;
                let inner = Rect {
                    x: panel.bounds.x + half,
                    y: panel.bounds.y + half,
                    width: panel.bounds.width - panel.border_width,
                    height: panel.bounds.height - panel.border_width,
                };
                add_rounded_rect(ctx, inner, panel.corner_radius - half)
            }
            Self::Neck(neck) => {
                let y = f64::from(neck.center_y);
                let (x1, h1) = (f64::from(neck.left.0), f64::from(neck.left.1));
                let (x2, h2) = (f64::from(neck.right.0), f64::from(neck.right.1));
                let (middle, pinch) = ((x1 + x2) / 2.0, f64::from(neck.pinch));
                ctx.move_to(x1, y - h1);
                ctx.quadratic_curve_to(middle, y - pinch, x2, y - h2);
                ctx.line_to(x2, y + h2);
                ctx.quadratic_curve_to(middle, y + pinch, x1, y + h1);
                ctx.close_path();
                Ok(())
            }
        }
    }
}

/// Recorta a lo que queda fuera de `piece`.
fn clip_outside(ctx: &CanvasRenderingContext2d, piece: &Piece) -> Result<(), JsValue> {
    ctx.begin_path();
    ctx.rect(-10_000.0, -10_000.0, 20_000.0, 20_000.0);
    piece.trace(ctx)?;
    ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
    Ok(())
}

/// Una sola sombra para todo el conjunto, sin sumarse donde las piezas se juntan.
fn paint_union_shadow(
    ctx: &CanvasRenderingContext2d,
    pieces: &[Piece],
    shadow: &Shadow,
) -> Result<(), JsValue> {
    let scale = device_scale(ctx);
    ctx.save();
    for piece in pieces {
        clip_outside(ctx, piece)?;
    }
    ctx.set_shadow_color(&css_color(shadow.color));
    ctx.set_shadow_blur(f64::from(shadow.blur) * scale);
    ctx.set_shadow_offset_x((FAR + f64::from(shadow.offset.0)) * scale);
    ctx.set_shadow_offset_y(f64::from(shadow.offset.1) * scale);
    ctx.translate(-FAR, 0.0)?;
    ctx.begin_path();
    for piece in pieces {
        piece.trace(ctx)?;
    }
    ctx.set_fill_style_str("#000");
    ctx.fill();
    ctx.restore();
    Ok(())
}

/// Pinta las gotas `drops` unidas por `necks`, con su sombra. El brillo sigue a la
/// primera.
pub fn paint_fused(
    ctx: &CanvasRenderingContext2d,
    drops: &[Panel],
    necks: &[Neck],
    shadow: Option<&Shadow>,
) -> Result<(), JsValue> {
    let visible: Vec<&Panel> = drops.iter().filter(|d| d.bounds.width >= 6.0).collect();
    let Some(&first) = visible.first() else {
        return Ok(());
    };
    let pieces: Vec<Piece> = visible
        .iter()
        .map(|panel| Piece::Drop(panel))
        .chain(necks.iter().map(Piece::Neck))
        .collect();
    let right = visible
        .iter()
        .map(|d| d.bounds.x + d.bounds.width)
        .fold(first.bounds.x, f32::max);
    let bottom = visible
        .iter()
        .map(|d| d.bounds.y + d.bounds.height)
        .fold(first.bounds.y, f32::max);
    let left = visible
        .iter()
        .map(|d| d.bounds.x)
        .fold(first.bounds.x, f32::min);
    let top = visible
        .iter()
        .map(|d| d.bounds.y)
        .fold(first.bounds.y, f32::min);
    let area = Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    };

    if let Some(shadow) = shadow {
        paint_union_shadow(ctx, &pieces, shadow)?;
    }

    ctx.save();
    ctx.begin_path();
    for piece in &pieces {
        piece.trace(ctx)?;
    }
    ctx.clip();
    blur_clipped_drop(ctx, area)?;
    ctx.restore();

    ctx.begin_path();
    for piece in &pieces {
        piece.trace(ctx)?;
    }
    ctx.set_fill_style_str(&css_color(first.tint));
    ctx.fill();
    ctx.set_fill_style_canvas_gradient(&sheen_gradient(ctx, first)?);
    ctx.fill();

    // El filo de cada pieza, solo por donde no la tapa otra.
    ctx.set_line_width(f64::from(first.border_width));
    for (index, piece) in pieces.iter().enumerate() {
        ctx.save();
        for (_, other) in pieces.iter().enumerate().filter(|(i, _)| *i != index) {
            clip_outside(ctx, other)?;
        }
        match piece {
            Piece::Drop(panel) => {
                ctx.set_stroke_style_canvas_gradient(&edge_gradient(ctx, panel)?);
            }
            Piece::Neck(_) => ctx.set_stroke_style_str(&css_color(first.border)),
        }
        ctx.begin_path();
        piece.trace(ctx)?;
        ctx.stroke();
        ctx.restore();
    }
    Ok(())
}

fn trace_lines(ctx: &CanvasRenderingContext2d, outlines: &[Vec<(f32, f32)>]) {
    for line in outlines {
        let mut points = line.iter().map(|&(x, y)| (f64::from(x), f64::from(y)));
        if let Some((x, y)) = points.next() {
            ctx.move_to(x, y);
            points.for_each(|(x, y)| ctx.line_to(x, y));
            ctx.close_path();
        }
    }
}

/// Pinta el contorno de un fluido (`fuse`) con el cristal de `look`.
pub fn paint_fluid(
    ctx: &CanvasRenderingContext2d,
    outlines: &[Vec<(f32, f32)>],
    look: &Panel,
    shadow: Option<&Shadow>,
) -> Result<(), JsValue> {
    let points = || outlines.iter().flatten().copied();
    let left = points().map(|p| p.0).fold(f32::MAX, f32::min);
    let top = points().map(|p| p.1).fold(f32::MAX, f32::min);
    let right = points().map(|p| p.0).fold(f32::MIN, f32::max);
    let bottom = points().map(|p| p.1).fold(f32::MIN, f32::max);
    if right <= left || bottom <= top {
        return Ok(());
    }
    let area = Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    };

    if let Some(shadow) = shadow {
        let scale = device_scale(ctx);
        ctx.save();
        ctx.begin_path();
        ctx.rect(-10_000.0, -10_000.0, 20_000.0, 20_000.0);
        trace_lines(ctx, outlines);
        ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
        ctx.set_shadow_color(&css_color(shadow.color));
        ctx.set_shadow_blur(f64::from(shadow.blur) * scale);
        ctx.set_shadow_offset_x((FAR + f64::from(shadow.offset.0)) * scale);
        ctx.set_shadow_offset_y(f64::from(shadow.offset.1) * scale);
        ctx.translate(-FAR, 0.0)?;
        ctx.begin_path();
        trace_lines(ctx, outlines);
        ctx.set_fill_style_str("#000");
        ctx.fill();
        ctx.restore();
    }

    ctx.save();
    ctx.begin_path();
    trace_lines(ctx, outlines);
    ctx.clip();
    blur_clipped_drop(ctx, area)?;
    ctx.restore();

    let whole = Panel {
        bounds: area,
        ..*look
    };
    ctx.begin_path();
    trace_lines(ctx, outlines);
    ctx.set_fill_style_str(&css_color(look.tint));
    ctx.fill();
    ctx.set_fill_style_canvas_gradient(&sheen_gradient(ctx, &whole)?);
    ctx.fill();
    ctx.set_line_width(f64::from(look.border_width));
    ctx.set_stroke_style_canvas_gradient(&edge_gradient(ctx, &whole)?);
    ctx.stroke();
    Ok(())
}

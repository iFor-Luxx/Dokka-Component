use dokka_scene::{DRAWING_SIDE, Drawing, Icon, IconImage, Rect, Shape};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::css_color::css_color;
use crate::fonts::ICON_FAMILY;
use crate::paint_text::set_font;
use crate::rounded_rect::trace_rounded_rect;

/// Pinta un dibujo de lienzo 100×100 dentro del cuadrado `side` en (`x`, `y`).
pub fn paint_drawing(
    ctx: &CanvasRenderingContext2d,
    drawing: &Drawing,
    x: f32,
    y: f32,
    side: f32,
) -> Result<(), JsValue> {
    ctx.save();
    ctx.translate(f64::from(x), f64::from(y))?;
    let scale = f64::from(side / DRAWING_SIDE);
    ctx.scale(scale, scale)?;
    for shape in &drawing.shapes {
        paint_shape(ctx, shape)?;
    }
    ctx.restore();
    Ok(())
}

fn paint_shape(ctx: &CanvasRenderingContext2d, shape: &Shape) -> Result<(), JsValue> {
    match shape {
        Shape::RoundedRect {
            x,
            y,
            width,
            height,
            radius,
            color,
        } => {
            let rect = Rect {
                x: *x,
                y: *y,
                width: *width,
                height: *height,
            };
            trace_rounded_rect(ctx, rect, *radius)?;
            ctx.set_fill_style_str(&css_color(*color));
            ctx.fill();
        }
        Shape::Circle {
            x,
            y,
            radius,
            color,
        } => {
            ctx.begin_path();
            ctx.arc(
                f64::from(*x),
                f64::from(*y),
                f64::from(*radius),
                0.0,
                std::f64::consts::TAU,
            )?;
            ctx.set_fill_style_str(&css_color(*color));
            ctx.fill();
        }
        Shape::Line {
            from,
            to,
            width,
            color,
        } => {
            ctx.begin_path();
            ctx.move_to(f64::from(from.0), f64::from(from.1));
            ctx.line_to(f64::from(to.0), f64::from(to.1));
            ctx.set_line_width(f64::from(*width));
            ctx.set_stroke_style_str(&css_color(*color));
            ctx.stroke();
        }
        Shape::Triangle { points, color } => {
            ctx.begin_path();
            ctx.move_to(f64::from(points[0].0), f64::from(points[0].1));
            ctx.line_to(f64::from(points[1].0), f64::from(points[1].1));
            ctx.line_to(f64::from(points[2].0), f64::from(points[2].1));
            ctx.close_path();
            ctx.set_fill_style_str(&css_color(*color));
            ctx.fill();
        }
        Shape::Text {
            text,
            x,
            y,
            size,
            is_bold,
            color,
        } => {
            set_font(ctx, *size, *is_bold);
            ctx.set_text_align("center");
            ctx.set_fill_style_str(&css_color(*color));
            ctx.fill_text(text, f64::from(*x), f64::from(*y))?;
        }
        Shape::Glyph {
            glyph,
            x,
            y,
            size,
            color,
        } => {
            ctx.set_font(&format!("{size}px {ICON_FAMILY}"));
            ctx.set_text_baseline("middle");
            ctx.set_text_align("center");
            ctx.set_fill_style_str(&css_color(*color));
            ctx.fill_text(&glyph.to_string(), f64::from(*x), f64::from(*y))?;
        }
    }
    Ok(())
}

/// Pinta un icono: su dibujo vectorial, o el color de relleno si todavía no
/// tiene imagen (los mapas de píxeles del dock no se usan en las demos).
pub fn paint_icon(ctx: &CanvasRenderingContext2d, icon: &Icon) -> Result<(), JsValue> {
    if let Some(IconImage::Drawing(drawing)) = &icon.image {
        return paint_drawing(ctx, drawing, icon.x, icon.y, icon.side);
    }
    let rect = Rect {
        x: icon.x,
        y: icon.y,
        width: icon.side,
        height: icon.side,
    };
    trace_rounded_rect(ctx, rect, icon.placeholder_radius)?;
    ctx.set_fill_style_str(&css_color(icon.placeholder));
    ctx.fill();
    Ok(())
}

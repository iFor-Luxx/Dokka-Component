use std::cell::RefCell;
use std::sync::Arc;

use dokka_scene::{Bitmap, DRAWING_SIDE, Drawing, Icon, IconImage, Rect, Shape};
use wasm_bindgen::{Clamped, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use crate::css_color::css_color;
use crate::fonts::ICON_FAMILY;
use crate::load_image::scratch_canvas;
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

/// Pinta un icono: su dibujo vectorial, su mapa de píxeles, o el color de relleno si
/// todavía no tiene imagen.
pub fn paint_icon(ctx: &CanvasRenderingContext2d, icon: &Icon) -> Result<(), JsValue> {
    match &icon.image {
        Some(IconImage::Drawing(drawing)) => {
            return paint_drawing(ctx, drawing, icon.x, icon.y, icon.side);
        }
        Some(IconImage::Pixels(bitmap)) => {
            return ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                &converted(bitmap)?,
                f64::from(icon.x),
                f64::from(icon.y),
                f64::from(icon.side),
                f64::from(icon.side),
            );
        }
        None => {}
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

/// Mapas que se guardan ya convertidos; al pasarse, se empieza de nuevo.
const CACHE_LIMIT: usize = 64;

thread_local! {
    /// Guarda el `Arc`: mientras esté aquí, su dirección no la ocupa otro mapa.
    static CONVERTED: RefCell<Vec<(Arc<Bitmap>, HtmlCanvasElement)>> =
        const { RefCell::new(Vec::new()) };
}

/// El lienzo de un mapa de píxeles. Convertirlo cuesta: se hace una sola vez.
fn converted(bitmap: &Arc<Bitmap>) -> Result<HtmlCanvasElement, JsValue> {
    let known = CONVERTED.with_borrow(|cache| {
        cache
            .iter()
            .find(|(other, _)| Arc::ptr_eq(other, bitmap))
            .map(|(_, canvas)| canvas.clone())
    });
    if let Some(canvas) = known {
        return Ok(canvas);
    }
    let canvas = convert(bitmap)?;
    CONVERTED.with_borrow_mut(|cache| {
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        cache.push((Arc::clone(bitmap), canvas.clone()));
    });
    Ok(canvas)
}

/// Pasa un mapa BGRA (alfa premultiplicado) a un lienzo.
fn convert(bitmap: &Bitmap) -> Result<HtmlCanvasElement, JsValue> {
    let (canvas, scratch) = scratch_canvas(bitmap.width, bitmap.height)?;
    let mut rgba = Vec::with_capacity(bitmap.pixels.len());
    for bgra in bitmap.pixels.as_chunks::<4>().0 {
        let alpha = u16::from(bgra[3]);
        let straight = |channel: u8| {
            ((u16::from(channel) * 255 + alpha / 2).checked_div(alpha))
                .map_or(0, |value| value.min(255) as u8)
        };
        rgba.extend_from_slice(&[
            straight(bgra[2]),
            straight(bgra[1]),
            straight(bgra[0]),
            bgra[3],
        ]);
    }
    let data = ImageData::new_with_u8_clamped_array_and_sh(
        Clamped(rgba.as_slice()),
        bitmap.width,
        bitmap.height,
    )?;
    scratch.put_image_data(&data, 0.0, 0.0)?;
    Ok(canvas)
}

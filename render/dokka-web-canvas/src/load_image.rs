use std::sync::Arc;

use dokka_scene::Bitmap;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

fn fail(message: &str) -> JsValue {
    JsValue::from_str(message)
}

/// Lienzo auxiliar cuadrado de `side` píxeles, con su contexto 2D.
pub(crate) fn scratch_canvas(
    side: u32,
    height: u32,
) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| fail("no hay documento"))?;
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
    canvas.set_width(side);
    canvas.set_height(height);
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or_else(|| fail("sin contexto 2d"))?
        .dyn_into()?;
    Ok((canvas, ctx))
}

/// Descarga una imagen (p. ej. un SVG del mismo origen), la rasteriza a `side`×`side`
/// (ajustada y centrada) y la entrega como `Bitmap` BGRA con alfa premultiplicado,
/// el mismo formato con el que la app recibe los iconos reales.
pub fn load_bitmap(
    url: &str,
    side: u32,
    on_ready: impl FnOnce(Arc<Bitmap>) + 'static,
) -> Result<(), JsValue> {
    let image = HtmlImageElement::new()?;
    let loaded = image.clone();
    let onload = Closure::once(move || {
        if let Ok(bitmap) = rasterize(&loaded, side) {
            on_ready(Arc::new(bitmap));
        }
    });
    image.set_onload(Some(onload.as_ref().unchecked_ref()));
    onload.forget();
    image.set_src(url);
    Ok(())
}

fn rasterize(image: &HtmlImageElement, side: u32) -> Result<Bitmap, JsValue> {
    let (_, ctx) = scratch_canvas(side, side)?;
    let (width, height) = (
        f64::from(image.natural_width()).max(1.0),
        f64::from(image.natural_height()).max(1.0),
    );
    let fit = f64::from(side) / width.max(height);
    let (draw_w, draw_h) = (width * fit, height * fit);
    let offset_x = (f64::from(side) - draw_w) / 2.0;
    let offset_y = (f64::from(side) - draw_h) / 2.0;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(
        image, offset_x, offset_y, draw_w, draw_h,
    )?;
    let data = ctx
        .get_image_data(0.0, 0.0, f64::from(side), f64::from(side))?
        .data();
    let mut pixels = Vec::with_capacity(data.len());
    for rgba in data.as_chunks::<4>().0 {
        let alpha = u16::from(rgba[3]);
        let premultiply = |channel: u8| ((u16::from(channel) * alpha + 127) / 255) as u8;
        pixels.extend_from_slice(&[
            premultiply(rgba[2]),
            premultiply(rgba[1]),
            premultiply(rgba[0]),
            rgba[3],
        ]);
    }
    Ok(Bitmap {
        width: side,
        height: side,
        pixels,
    })
}

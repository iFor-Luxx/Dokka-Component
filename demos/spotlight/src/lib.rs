//! Demo del buscador. Pulsa la barra para que salgan los accesos; escribe para
//! ver resultados. Flechas para moverte, Intro para elegir y Esc para volver.

mod data;
mod state;
mod style;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dokka_scene::Bitmap;
use dokka_web_canvas::{Demo, Input, Response, load_bitmap, paint_backdrop, run, text_width};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::SearchDemo;

impl Demo for SearchDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        // La barra y todo lo que se abre bajo ella.
        let (bar, scale) = (Self::bounds(size), Self::scale(size));
        Some(dokka_scene::Rect {
            x: bar.x * scale,
            y: bar.y * scale,
            width: bar.width * scale,
            height: size.1 - bar.y * scale,
        })
    }

    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(490.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let mut props = self.props();
        // El buscador no mide texto: se lo decimos desde aquí.
        let size_of_text = dokka_theme::search::SEARCH_TEXT_SIZE;
        props.query_width = text_width(ctx, &props.query, size_of_text, false)?;
        if let Some(rest) = dokka_spotlight::spotlight_completion(&props) {
            props.completion_width = text_width(ctx, &rest, size_of_text, false)?;
        }
        let scale = f64::from(Self::scale(size));
        ctx.save();
        ctx.scale(scale, scale)?;
        let painted = style::paint(ctx, Self::bounds(size), &props);
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        self.handle(input, size)
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.advance(now_ms);
        true
    }
}

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
    let images: Rc<RefCell<Vec<Option<Arc<Bitmap>>>>> =
        Rc::new(RefCell::new(vec![None; data::APPS.len()]));
    for (index, (_, file)) in data::APPS.iter().enumerate() {
        let images = Rc::clone(&images);
        load_bitmap(&format!("../iconos/{file}.svg"), 128, move |bitmap| {
            if let Some(slot) = images.borrow_mut().get_mut(index) {
                *slot = Some(bitmap);
            }
        })?;
    }
    Ok(SearchDemo::new(images))
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}

//! Demo de lista y tabla dentro de una ventana: la lista agrupada, la tabla de
//! columnas y el árbol.

mod data;
mod paint;
mod state;
mod tip;

use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::TableDemo;

const HEIGHT: f32 = 480.0;

impl Demo for TableDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.paint(ctx, size)
    }

    fn input(&mut self, input: Input, _size: (f32, f32)) -> Response {
        self.handle(input)
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.choose_variant(id)
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.advance(now_ms)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(TableDemo::new())
}

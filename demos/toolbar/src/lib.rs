//! Demo de la barra de herramientas: una ventana de archivos o de notas cuyo
//! contenido pasa por debajo. Pulsa los grupos, despliega la lupa, abre ⋯ o »
//! y desplaza con la rueda. Con el teclado: flechas, Intro y Escape.

mod content;
mod groups;
mod menu;
mod paint;
mod state;

use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::ToolbarDemo;

const HEIGHT: f32 = 440.0;

impl Demo for ToolbarDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.paint(ctx, size)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        self.handle(input, size)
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
    run(ToolbarDemo::new())
}

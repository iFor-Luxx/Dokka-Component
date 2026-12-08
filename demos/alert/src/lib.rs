//! Demo de la alerta sobre una ventana: confirmar, una acción destructiva con su
//! casilla y una contraseña (la buena es 1234; con otra se sacude).

mod cases;
mod glass;
mod paint;
mod state;

use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::AlertDemo;

const HEIGHT: f32 = 440.0;

impl Demo for AlertDemo {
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
    run(AlertDemo::new())
}

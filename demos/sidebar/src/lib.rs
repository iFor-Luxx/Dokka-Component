//! Demo de la barra lateral dentro de una ventana: la de Archivos, la de Notas
//! y la de Ajustes. Flota sobre el contenido, llega al borde o queda fija a
//! su lado como en Settings Window.

mod data;
mod glass;
mod paint;
mod state;

use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::SidebarDemo;

const HEIGHT: f32 = 480.0;

impl Demo for SidebarDemo {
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
    run(SidebarDemo::new())
}

//! Demo de los widgets: todos juntos en un escritorio, o uno solo con el tamaño
//! que se elija. El estilo y el tinte valen para los dos casos.

mod desktop;
mod sample_battery;
mod sample_calendar;
mod sample_clock;
mod sample_music;
mod sample_reminders;
mod sample_weather;
mod stage;
mod state;

use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::WidgetsDemo;

const HEIGHT: f32 = 580.0;

impl Demo for WidgetsDemo {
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
        self.choose(id)
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.advance(now_ms)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(WidgetsDemo::new())
}

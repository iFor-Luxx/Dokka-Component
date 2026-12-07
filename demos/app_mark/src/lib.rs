//! Demo del azulejo de la aplicación en dos tamaños.

use dokka_app_mark::app_mark;
use dokka_web_canvas::paint_icon;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct Piece;

impl Demo for Piece {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(220.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let theme = dokka_theme::light();
        let (cx, cy) = (size.0 / 2.0, size.1 / 2.0);
        paint_icon(ctx, &app_mark(&theme, cx - 100.0, cy - 34.0, 68.0))?;
        paint_icon(ctx, &app_mark(&theme, cx + 4.0, cy - 48.0, 96.0))?;
        Ok(())
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(Piece)
}

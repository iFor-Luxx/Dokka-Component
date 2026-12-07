//! Demo de la etiqueta de aviso.

use dokka_scene::Rect;
use dokka_tag::{tag, tag_size};
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, run};
use dokka_web_canvas::{paint_panel, paint_text};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct Piece;

impl Demo for Piece {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(180.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let theme = dokka_theme::light();
        let (cx, cy) = (size.0 / 2.0, size.1 / 2.0);
        let size = tag_size();
        let bounds = Rect {
            x: cx - size.width / 2.0,
            y: cy - size.height / 2.0,
            width: size.width,
            height: size.height,
        };
        let (panel, text) = tag(&theme, bounds, "Versión de prueba");
        paint_panel(ctx, &panel)?;
        paint_text(ctx, &text)?;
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

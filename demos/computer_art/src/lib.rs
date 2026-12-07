//! Demo de los dos dibujos de equipo.

use dokka_computer_art::computer_art;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_icon, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const SIDE: f32 = 144.0;

struct ArtDemo {
    theme: Theme,
}

impl Demo for ArtDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let side = SIDE.min(size.0 / 2.0 - 24.0);
        let top = (size.1 - side) / 2.0;
        for (center, portable) in [(size.0 * 0.3, false), (size.0 * 0.7, true)] {
            paint_icon(
                ctx,
                &computer_art(&self.theme, center - side / 2.0, top, side, portable),
            )?;
        }
        Ok(())
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ArtDemo {
        theme: dokka_theme::light(),
    })
}

//! Demo de la insignia de estado: las dos variantes.

use dokka_status_badge::{StatusKind, status_badge, status_badge_side};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_icon, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const GAP: f32 = 40.0;

struct BadgeDemo {
    theme: Theme,
}

impl Demo for BadgeDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(220.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let side = status_badge_side();
        let left = (size.0 - side * 2.0 - GAP) / 2.0;
        let top = (size.1 - side) / 2.0;
        for (index, kind) in [StatusKind::Success, StatusKind::Warning]
            .into_iter()
            .enumerate()
        {
            let x = left + index as f32 * (side + GAP);
            paint_icon(ctx, &status_badge(&self.theme, x, top, side, kind))?;
        }
        Ok(())
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(BadgeDemo {
        theme: dokka_theme::light(),
    })
}

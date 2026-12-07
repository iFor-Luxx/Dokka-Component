//! Demo de la barra de progreso: pulsa o arrastra para cambiar el valor.

use dokka_progress_bar::{progress_bar, progress_bar_size};
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_backdrop, paint_panel, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Margen para poder pulsar una barra tan fina.
const REACH: f32 = 16.0;

struct ProgressDemo {
    theme: Theme,
    fraction: f32,
    dragging: bool,
}

impl ProgressDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        centered(progress_bar_size(), size)
    }

    fn over(size: (f32, f32), x: f32, y: f32) -> bool {
        let bar = Self::bounds(size);
        x >= bar.x - REACH && x <= bar.x + bar.width + REACH && (y - bar.y).abs() <= REACH
    }
}

impl Demo for ProgressDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        for panel in progress_bar(&self.theme, Self::bounds(size), self.fraction) {
            paint_panel(ctx, &panel)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bar = Self::bounds(size);
        let value = |x: f32| ((x - bar.x) / bar.width).clamp(0.0, 1.0);
        let (redraw, pointer) = match input {
            Input::Down { x, y } if Self::over(size, x, y) => {
                self.dragging = true;
                self.fraction = value(x);
                (true, true)
            }
            Input::Move { x, y } => {
                if self.dragging {
                    self.fraction = value(x);
                }
                (self.dragging, self.dragging || Self::over(size, x, y))
            }
            Input::Up { .. } | Input::Leave => {
                self.dragging = false;
                (false, false)
            }
            _ => (false, false),
        };
        Response { redraw, pointer }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ProgressDemo {
        theme: dokka_theme::light(),
        fraction: 0.6,
        dragging: false,
    })
}

//! Demo del enlace: al pulsarlo cuenta las veces.

use dokka_link::{link, link_hit};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_text, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Ancho aproximado de la etiqueta, para saber dónde se puede pulsar.
const TEXT_WIDTH: f32 = 90.0;

struct LinkDemo {
    theme: Theme,
    clicks: u32,
}

impl LinkDemo {
    fn over(size: (f32, f32), x: f32, y: f32) -> bool {
        link_hit(size.0 / 2.0, size.1 / 2.0, TEXT_WIDTH, x, y)
    }
}

impl Demo for LinkDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (x, y) = (size.0 / 2.0, size.1 / 2.0);
        paint_text(ctx, &link(&self.theme, x, y, "Ver opciones"))?;
        if self.clicks > 0 {
            let times = if self.clicks == 1 { "vez" } else { "veces" };
            let count = format!("Pulsado {} {times}", self.clicks);
            paint_text(ctx, &link(&self.theme, x, y + 32.0, &count))?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } if Self::over(size, x, y) => {
                self.clicks = self.clicks.saturating_add(1);
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: Self::over(size, x, y),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(LinkDemo {
        theme: dokka_theme::light(),
        clicks: 0,
    })
}

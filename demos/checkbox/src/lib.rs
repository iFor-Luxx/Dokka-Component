//! Demo de la casilla: pulsa para marcarla.

use dokka_checkbox::{checkbox, checkbox_hit};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Ancho aproximado del texto.
const TEXT_WIDTH: f32 = 180.0;

struct CheckboxDemo {
    theme: Theme,
    checked: bool,
}

impl CheckboxDemo {
    fn origin(size: (f32, f32)) -> (f32, f32) {
        (size.0 / 2.0 - 107.0, size.1 / 2.0)
    }

    fn over(size: (f32, f32), x: f32, y: f32) -> bool {
        let (left, middle) = Self::origin(size);
        checkbox_hit(left, middle, TEXT_WIDTH, x, y)
    }
}

impl Demo for CheckboxDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(180.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (x, y) = Self::origin(size);
        let (panel, mark, text) = checkbox(
            &self.theme,
            x,
            y,
            "Borrar también mis ajustes",
            self.checked,
        );
        paint_panel(ctx, &panel)?;
        if let Some(mark) = mark {
            paint_icon(ctx, &mark)?;
        }
        paint_text(ctx, &text)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } if Self::over(size, x, y) => {
                self.checked = !self.checked;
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
    run(CheckboxDemo {
        theme: dokka_theme::light(),
        checked: true,
    })
}

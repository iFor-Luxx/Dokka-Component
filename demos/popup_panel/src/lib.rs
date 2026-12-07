//! Demo del panel emergente: sigue al cursor y se coloca encima con `place_above`.

use dokka_popup_panel::{place_above, popup_panel, text};
use dokka_scene::Size;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_glass, paint_text, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const SIZE: Size = Size {
    width: 220.0,
    height: 96.0,
};

struct PopupDemo {
    theme: Theme,
    cursor: Option<(f32, f32)>,
}

impl Demo for PopupDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        // Sin cursor, el panel queda al centro.
        let (x, y) = self
            .cursor
            .unwrap_or((size.0 / 2.0, size.1 / 2.0 + SIZE.height / 2.0));
        let bounds = place_above(SIZE, x, y - 14.0, size.0);
        paint_glass(ctx, &popup_panel(&self.theme, bounds))?;
        let center_x = bounds.x + bounds.width / 2.0;
        paint_text(
            ctx,
            &text(
                &self.theme,
                "Panel emergente".to_string(),
                (center_x, bounds.y + 34.0),
                15.0,
                true,
            ),
        )?;
        paint_text(
            ctx,
            &text(
                &self.theme,
                "Se coloca sobre el cursor".to_string(),
                (center_x, bounds.y + 62.0),
                13.0,
                false,
            ),
        )
    }

    fn input(&mut self, input: Input, _size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => {
                self.cursor = Some((x, y));
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            Input::Leave => {
                self.cursor = None;
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(PopupDemo {
        theme: dokka_theme::light(),
        cursor: None,
    })
}

//! Demo del interruptor: el componente real, pintado en un `<canvas>`.
//!
//! Dentro de la tarjeta de ajustes de siempre. Como en Dokka para Windows, el
//! tirador cambia de sitio al instante (esa app no lo anima).

mod layout;

use dokka_settings_group::{group_labels, group_panel};
use dokka_switch::{SwitchProps, switch_panels};
use dokka_theme::Theme;

use dokka_web_canvas::{
    Demo, Input, Response, glass_card, paint_glass, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct SwitchDemo {
    theme: Theme,
    on: bool,
}

impl SwitchDemo {
    fn over_switch(&self, size: (f32, f32), x: f32, y: f32) -> bool {
        let (ox, oy) = layout::origin(size.0, size.1);
        let t = layout::touch();
        let (x, y) = (x - ox, y - oy);
        x >= t.x && x < t.x + t.width && y >= t.y && y < t.y + t.height
    }
}

impl Demo for SwitchDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let (x, y) = layout::origin(size.0, size.1);
        ctx.translate(f64::from(x), f64::from(y))?;

        let group = layout::group();
        paint_glass(
            ctx,
            &glass_card(&self.theme, group_panel(&self.theme, &group)),
        )?;
        for text in group_labels(&self.theme, &group, &[false]) {
            paint_text(ctx, &text)?;
        }
        for panel in switch_panels(&self.theme, layout::touch(), &SwitchProps { on: self.on }) {
            paint_panel(ctx, &panel)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } if self.over_switch(size, x, y) => {
                self.on = !self.on;
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: self.over_switch(size, x, y),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SwitchDemo {
        theme: dokka_theme::light(),
        on: false,
    })
}

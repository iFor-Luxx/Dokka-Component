//! Demo de la tarjeta de opciones: pulsa los interruptores.

use dokka_option_card::{OptionRow, option_card, option_card_hit, option_card_size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const LABELS: [&str; 2] = ["Abrir al iniciar sesión", "Crear acceso directo"];

struct OptionCardDemo {
    theme: Theme,
    on: [bool; 2],
}

impl OptionCardDemo {
    fn scale(size: (f32, f32)) -> f32 {
        (size.0 / (option_card_size(2).width + 32.0)).min(1.0)
    }

    fn origin(size: (f32, f32)) -> (f32, f32) {
        let card = option_card_size(LABELS.len());
        let k = Self::scale(size);
        (
            (size.0 / k - card.width) / 2.0,
            (size.1 / k - card.height) / 2.0,
        )
    }

    fn under(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        let (left, top) = Self::origin(size);
        let k = Self::scale(size);
        option_card_hit(left, top, LABELS.len(), x / k, y / k)
    }
}

impl Demo for OptionCardDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(220.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let rows: Vec<OptionRow<'_>> = LABELS
            .iter()
            .zip(self.on)
            .map(|(label, on)| OptionRow { label, on })
            .collect();
        let (left, top) = Self::origin(size);
        let k = f64::from(Self::scale(size));
        ctx.save();
        ctx.scale(k, k)?;
        let (panels, texts, dividers) = option_card(&self.theme, left, top, &rows);
        for panel in &panels {
            paint_panel(ctx, panel)?;
        }
        for divider in &dividers {
            paint_divider(ctx, divider);
        }
        for text in &texts {
            paint_text(ctx, text)?;
        }
        ctx.restore();
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } => {
                let hit = Self::under(size, x, y);
                if let Some(value) = hit.and_then(|index| self.on.get_mut(index)) {
                    *value = !*value;
                }
                Response {
                    redraw: hit.is_some(),
                    pointer: hit.is_some(),
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: Self::under(size, x, y).is_some(),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(OptionCardDemo {
        theme: dokka_theme::light(),
        on: [true, false],
    })
}

//! Demo de la etiqueta flotante: pasa el cursor por un icono para ver su nombre.

use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_tooltip::tooltip;
use dokka_web_canvas::{Demo, Input, Response, contains, paint_label, paint_panel, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const NAMES: [&str; 4] = ["Buscar", "Música", "Ajustes", "Papelera"];
const SIDE: f32 = 60.0;
const GAP: f32 = 24.0;

struct TooltipDemo {
    theme: Theme,
    hovered: Option<usize>,
}

fn target(size: (f32, f32), index: usize) -> Rect {
    let total = NAMES.len() as f32 * SIDE + (NAMES.len() as f32 - 1.0) * GAP;
    Rect {
        x: (size.0 - total) / 2.0 + index as f32 * (SIDE + GAP),
        y: size.1 / 2.0,
        width: SIDE,
        height: SIDE,
    }
}

impl Demo for TooltipDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        for (index, color) in self
            .theme
            .settings
            .badge
            .iter()
            .take(NAMES.len())
            .enumerate()
        {
            paint_panel(
                ctx,
                &Panel {
                    bounds: target(size, index),
                    corner_radius: 16.0,
                    border_width: 0.0,
                    tint: *color,
                    border: *color,
                },
            )?;
        }
        if let Some(index) = self.hovered {
            let rect = target(size, index);
            paint_label(
                ctx,
                &tooltip(&self.theme, NAMES[index], rect.x + rect.width / 2.0, rect.y),
            )?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => {
                let hovered = (0..NAMES.len()).find(|&i| contains(&target(size, i), x, y));
                let changed = hovered != self.hovered;
                self.hovered = hovered;
                Response {
                    redraw: changed,
                    pointer: false,
                }
            }
            Input::Leave => Response {
                redraw: self.hovered.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(TooltipDemo {
        theme: dokka_theme::light(),
        hovered: None,
    })
}

//! Demo de la tarjeta de ajustes: varias filas con divisores; pulsa una fila para atenuarla.

use dokka_scene::Rect;
use dokka_settings_group::{
    SettingsGroupProps, group_dividers, group_labels, group_panel, row_bounds_for,
};
use dokka_theme::{Theme, settings as measures};
use dokka_web_canvas::{
    Demo, Input, Response, contains, glass_card, paint_backdrop, paint_divider, paint_glass,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const ROWS: [&str; 4] = [
    "Mostrar en la barra",
    "Ocultar automáticamente",
    "Reproducir sonido al iniciar",
    "Abrir al iniciar sesión",
];

struct GroupDemo {
    theme: Theme,
    dim: [bool; 4],
}

fn props() -> SettingsGroupProps {
    SettingsGroupProps {
        top: 0.0,
        rows: ROWS.iter().map(|r| (*r).to_string()).collect(),
        heights: vec![measures::CONTENT_ROW_HEIGHT; ROWS.len()],
        width: measures::CONTENT_WIDTH,
    }
}

fn origin(size: (f32, f32)) -> (f32, f32) {
    let total = measures::CONTENT_ROW_HEIGHT * ROWS.len() as f32;
    (
        (size.0 - measures::CONTENT_WIDTH) / 2.0 - measures::CONTENT_LEFT,
        (size.1 - total) / 2.0,
    )
}

fn row_at(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
    let (ox, oy) = origin(size);
    let group = props();
    (0..ROWS.len()).find(|&i| {
        let row: Rect = row_bounds_for(group.top, &group.heights, i, group.width);
        contains(&row, x - ox, y - oy)
    })
}

impl Demo for GroupDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (x, y) = origin(size);
        ctx.translate(f64::from(x), f64::from(y))?;
        let group = props();
        paint_glass(
            ctx,
            &glass_card(&self.theme, group_panel(&self.theme, &group)),
        )?;
        for divider in group_dividers(&self.theme, &group) {
            paint_divider(ctx, &divider);
        }
        for text in group_labels(&self.theme, &group, &self.dim) {
            paint_text(ctx, &text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } => {
                if let Some(index) = row_at(size, x, y) {
                    self.dim[index] = !self.dim[index];
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: row_at(size, x, y).is_some(),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(GroupDemo {
        theme: dokka_theme::light(),
        dim: [false; 4],
    })
}

//! Demo del editor de fecha: cada botón suma o resta en su campo.

use dokka_date_stepper::{date_stepper, date_stepper_hit};
use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 56.0;
/// Menor y mayor valor de cada campo.
const LIMITS: [(u16, u16); 5] = [(1, 31), (1, 12), (0, 99), (0, 23), (0, 59)];

/// Fondo de la ventana de ajustes donde vive la pieza.
fn stage(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    size: (f32, f32),
) -> Result<(), JsValue> {
    paint_backdrop(ctx, size.0, size.1);
    paint_panel(
        ctx,
        &Panel {
            bounds: Rect {
                x: bounds.x - PAD,
                y: bounds.y - PAD,
                width: bounds.width + PAD * 2.0,
                height: bounds.height + PAD * 2.0,
            },
            corner_radius: 20.0,
            border_width: 1.0,
            tint: theme.settings.window,
            border: theme.settings.window_border,
        },
    )
}

struct StepperDemo {
    theme: Theme,
    values: [u16; 5],
    hovered: bool,
}

impl StepperDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        let width = WIDTH.min(size.0 - PAD * 4.0);
        Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - HEIGHT) / 2.0,
            width,
            height: HEIGHT,
        }
    }
}

impl Demo for StepperDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let bounds = Self::bounds(size);
        stage(ctx, &self.theme, bounds, size)?;
        let (icons, texts) = date_stepper(&self.theme, bounds, self.values);
        for icon in &icons {
            paint_icon(ctx, icon)?;
        }
        for text in &texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        let mut redraw = false;
        match input {
            Input::Move { x, y } => self.hovered = date_stepper_hit(bounds, x, y).is_some(),
            Input::Down { x, y } => {
                if let Some((field, step)) = date_stepper_hit(bounds, x, y)
                    && let Some(value) = self.values.get_mut(field)
                    && let Some((low, high)) = LIMITS.get(field).copied()
                {
                    // Al pasar de un extremo se vuelve por el otro.
                    *value = match step {
                        1 if *value >= high => low,
                        1 => *value + 1,
                        _ if *value <= low => high,
                        _ => *value - 1,
                    };
                    redraw = true;
                }
            }
            Input::Leave => self.hovered = false,
            _ => {}
        }
        Response {
            redraw,
            pointer: self.hovered,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(StepperDemo {
        theme: dokka_theme::light(),
        values: [7, 12, 26, 9, 30],
        hovered: false,
    })
}

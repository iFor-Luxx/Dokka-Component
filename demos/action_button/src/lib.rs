//! Demo del botón de página: resalta y cuenta las pulsaciones.

use dokka_action_button::{action_button, action_button_hit, action_button_size};
use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_panel, paint_text, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;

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

struct ButtonDemo {
    theme: Theme,
    hovered: bool,
    clicks: u32,
}

impl ButtonDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        let button = action_button_size();
        Rect {
            x: (size.0 - button.width) / 2.0,
            y: (size.1 - button.height) / 2.0,
            width: button.width,
            height: button.height,
        }
    }
}

impl Demo for ButtonDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let bounds = Self::bounds(size);
        stage(ctx, &self.theme, bounds, size)?;
        let (panels, text) = action_button(&self.theme, bounds, "Más información…", self.hovered);
        for panel in &panels {
            paint_panel(ctx, panel)?;
        }
        paint_text(ctx, &text)?;
        if self.clicks > 0 {
            let times = if self.clicks == 1 { "vez" } else { "veces" };
            paint_text(
                ctx,
                &Text {
                    x: size.0 / 2.0,
                    center_y: bounds.y + bounds.height + PAD + 20.0,
                    content: format!("Pulsado {} {times}", self.clicks),
                    size: 13.0,
                    is_bold: false,
                    color: self.theme.settings.card_text,
                    align: TextAlign::Center,
                },
            )?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        let before = (self.hovered, self.clicks);
        match input {
            Input::Move { x, y } => self.hovered = action_button_hit(bounds, x, y),
            Input::Down { x, y } if action_button_hit(bounds, x, y) => self.clicks += 1,
            Input::Leave => self.hovered = false,
            _ => {}
        }
        Response {
            redraw: before != (self.hovered, self.clicks),
            pointer: self.hovered,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ButtonDemo {
        theme: dokka_theme::light(),
        hovered: false,
        clicks: 0,
    })
}

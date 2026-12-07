//! Demo del botón: responde al pasar y al pulsar; el sitio elige el tono.

use dokka_button::{ButtonProps, ButtonSize, ButtonStyle, button, button_height, button_hit};
use dokka_scene::{Rect, Size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, centered, paint_backdrop, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 200.0;
const GAP: f32 = 16.0;
const SIZES: [ButtonSize; 2] = [ButtonSize::Regular, ButtonSize::Large];

struct ButtonDemo {
    theme: Theme,
    style: ButtonStyle,
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl ButtonDemo {
    /// Los dos tamaños, uno encima del otro.
    fn bounds(size: (f32, f32)) -> [Rect; 2] {
        let [small, large] = SIZES.map(button_height);
        let all = centered(
            Size {
                width: WIDTH,
                height: small + GAP + large,
            },
            size,
        );
        [
            Rect {
                height: small,
                ..all
            },
            Rect {
                y: all.y + small + GAP,
                height: large,
                ..all
            },
        ]
    }

    fn under(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        Self::bounds(size)
            .iter()
            .position(|bounds| button_hit(*bounds, x, y))
    }
}

impl Demo for ButtonDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(240.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let label = match self.style {
            ButtonStyle::Accent => "Continuar",
            ButtonStyle::Muted => "Cancelar",
            ButtonStyle::Danger => "Eliminar",
        };
        for (index, bounds) in Self::bounds(size).into_iter().enumerate() {
            let props = ButtonProps {
                label,
                style: self.style,
                size: SIZES[index],
                hovered: self.hovered == Some(index),
                pressed: self.pressed == Some(index),
            };
            let (panel, text) = button(&self.theme, bounds, &props);
            paint_panel(ctx, &panel)?;
            paint_text(ctx, &text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = (self.hovered, self.pressed);
        match input {
            Input::Move { x, y } => self.hovered = Self::under(size, x, y),
            Input::Down { x, y } => self.pressed = Self::under(size, x, y),
            Input::Up { .. } => self.pressed = None,
            Input::Leave => (self.hovered, self.pressed) = (None, None),
            _ => {}
        }
        Response {
            redraw: before != (self.hovered, self.pressed),
            pointer: self.hovered.is_some(),
        }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "principal" => ButtonStyle::Accent,
            "secundario" => ButtonStyle::Muted,
            "peligro" => ButtonStyle::Danger,
            _ => return false,
        };
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ButtonDemo {
        theme: dokka_theme::light(),
        style: ButtonStyle::Accent,
        hovered: None,
        pressed: None,
    })
}

//! Demo del botón redondo: cerrar y volver, con respuesta al pasar y pulsar.

use dokka_round_button::{
    RoundButtonProps, RoundGlyph, round_button, round_button_hit, round_button_side,
};
use dokka_scene::{Rect, Size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, centered, paint_backdrop, paint_icon, paint_panel, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const GAP: f32 = 24.0;
const GLYPHS: [RoundGlyph; 2] = [RoundGlyph::Back, RoundGlyph::Close];

struct RoundButtonDemo {
    theme: Theme,
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl RoundButtonDemo {
    fn bounds(size: (f32, f32)) -> [Rect; 2] {
        let side = round_button_side();
        let all = centered(
            Size {
                width: side * 2.0 + GAP,
                height: side,
            },
            size,
        );
        let left = Rect { width: side, ..all };
        [
            left,
            Rect {
                x: left.x + side + GAP,
                ..left
            },
        ]
    }

    fn under(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        Self::bounds(size)
            .iter()
            .position(|bounds| round_button_hit(*bounds, x, y))
    }
}

impl Demo for RoundButtonDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        for (index, bounds) in Self::bounds(size).into_iter().enumerate() {
            let props = RoundButtonProps {
                glyph: GLYPHS[index],
                hovered: self.hovered == Some(index),
                pressed: self.pressed == Some(index),
            };
            let (panel, icon) = round_button(&self.theme, bounds, &props);
            paint_panel(ctx, &panel)?;
            paint_icon(ctx, &icon)?;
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
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(RoundButtonDemo {
        theme: dokka_theme::light(),
        hovered: None,
        pressed: None,
    })
}

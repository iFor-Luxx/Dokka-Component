//! Demo del botón: responde al pasar y al pulsar; el sitio elige entre el de
//! píldora y el redondo.

use dokka_button::{
    ButtonProps, ButtonSize, ButtonStyle, RoundButtonProps, RoundGlyph, button, button_height,
    button_hit, round_button, round_button_hit, round_button_side,
};
use dokka_scene::{Rect, Size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, centered, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 116.0;
const GAP: f32 = 14.0;
/// Los tres tipos, de arriba abajo, con su texto de ejemplo.
const TYPES: [(ButtonStyle, &str); 3] = [
    (ButtonStyle::Danger, "Eliminar"),
    (ButtonStyle::Muted, "Cancelar"),
    (ButtonStyle::Accent, "Continuar"),
];
const ROUND_GAP: f32 = 24.0;
const GLYPHS: [RoundGlyph; 2] = [RoundGlyph::Back, RoundGlyph::Close];

struct ButtonDemo {
    theme: Theme,
    /// Se muestra el botón redondo.
    round: bool,
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl ButtonDemo {
    /// Los tres tipos, uno encima del otro.
    fn bounds(size: (f32, f32)) -> [Rect; 3] {
        let height = button_height(ButtonSize::Regular);
        let all = centered(
            Size {
                width: WIDTH,
                height: height * 3.0 + GAP * 2.0,
            },
            size,
        );
        [0.0, 1.0, 2.0].map(|row| Rect {
            y: all.y + row * (height + GAP),
            height,
            ..all
        })
    }

    /// Volver y cerrar, uno al lado del otro.
    fn round_bounds(size: (f32, f32)) -> [Rect; 2] {
        let side = round_button_side();
        let all = centered(
            Size {
                width: side * 2.0 + ROUND_GAP,
                height: side,
            },
            size,
        );
        let left = Rect { width: side, ..all };
        [
            left,
            Rect {
                x: left.x + side + ROUND_GAP,
                ..left
            },
        ]
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        if self.round {
            Self::round_bounds(size)
                .iter()
                .position(|bounds| round_button_hit(*bounds, x, y))
        } else {
            Self::bounds(size)
                .iter()
                .position(|bounds| button_hit(*bounds, x, y))
        }
    }
}

impl Demo for ButtonDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(240.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        if self.round {
            for (index, bounds) in Self::round_bounds(size).into_iter().enumerate() {
                let props = RoundButtonProps {
                    glyph: GLYPHS[index],
                    hovered: self.hovered == Some(index),
                    pressed: self.pressed == Some(index),
                };
                let (panel, icon) = round_button(&self.theme, bounds, &props);
                paint_panel(ctx, &panel)?;
                paint_icon(ctx, &icon)?;
            }
            return Ok(());
        }
        let rows = Self::bounds(size).into_iter().zip(TYPES);
        for (index, (bounds, (style, label))) in rows.enumerate() {
            let props = ButtonProps {
                label,
                style,
                size: ButtonSize::Regular,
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
            Input::Move { x, y } => self.hovered = self.under(size, x, y),
            Input::Down { x, y } => self.pressed = self.under(size, x, y),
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
        self.round = match id {
            "button" => false,
            "round" => true,
            _ => return false,
        };
        (self.hovered, self.pressed) = (None, None);
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ButtonDemo {
        theme: dokka_theme::light(),
        round: false,
        hovered: None,
        pressed: None,
    })
}

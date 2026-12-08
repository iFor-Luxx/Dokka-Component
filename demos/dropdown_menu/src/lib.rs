//! Demo del menú desplegable, en sus dos estilos: pulsa el botón; con el teclado, flechas, Intro y
//! Escape.

pub mod compact;
mod morph;
mod paint;
mod rows;
mod state;

use dokka_dropdown_menu::DropdownStyle;
use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::MenuDemo;

const HEIGHT: f32 = 340.0;

impl Demo for MenuDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.paint(ctx, size)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        self.handle(input, size)
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let style = match id {
            "iconos" => DropdownStyle::Actions,
            "compacto" => DropdownStyle::Compact,
            _ => return false,
        };
        self.restyle(style);
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.advance(now_ms)
    }
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(MenuDemo::new())
}

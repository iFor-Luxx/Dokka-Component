//! Demo del separador del dock.

use dokka_dock_separator::{dock_separator, dock_separator_size};
use dokka_scene::{Color, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, backdrop_color, paint_backdrop, paint_divider, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// En claro los blancos translúcidos del dock no se ven sobre el fondo de la demo.
fn demo_theme() -> Theme {
    let mut theme = dokka_theme::light();
    if backdrop_color().red >= 128 {
        theme.dock.background = Color::rgba(255, 255, 255, 170);
        theme.dock.border = Color::rgba(0, 0, 0, 28);
        theme.dock.placeholder = Color::rgba(0, 0, 0, 30);
        theme.dock.divider = Color::rgba(0, 0, 0, 50);
        theme.dock.running_dot = Color::rgba(30, 30, 32, 210);
    }
    theme
}

struct Piece;

impl Demo for Piece {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let theme = demo_theme();
        let (cx, cy) = (size.0 / 2.0, size.1 / 2.0);
        let line = dock_separator_size(1.0);
        let bounds = Rect {
            x: cx,
            y: cy - line.height / 2.0,
            width: line.width,
            height: line.height,
        };
        paint_divider(ctx, &dock_separator(&theme, bounds));
        Ok(())
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(Piece)
}

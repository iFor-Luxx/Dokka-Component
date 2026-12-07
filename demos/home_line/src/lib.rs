//! Demo de la línea que deja el dock al ocultarse.

use dokka_home_line::{home_line, home_line_bounds};
use dokka_model::DockPosition;
use dokka_scene::{Color, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, backdrop_color, paint_backdrop, paint_panel, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// En claro los blancos translúcidos del dock no se ven sobre el fondo de la demo.
fn demo_theme() -> Theme {
    let mut theme = dokka_theme::light();
    if backdrop_color().red >= 128 {
        theme.dock.home_line = Color::rgba(0, 0, 0, 110);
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
        let screen = Rect {
            x: cx - 200.0,
            y: cy - 70.0,
            width: 400.0,
            height: 140.0,
        };
        let bounds = home_line_bounds(screen, DockPosition::Bottom);
        paint_panel(ctx, &home_line(&theme, bounds))?;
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

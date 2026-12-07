//! Demo del punto de app abierta, bajo un icono.

use dokka_model::DockPosition;
use dokka_running_dot::running_dot;
use dokka_scene::{Color, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, paint_backdrop, paint_dot, paint_panel, run,
};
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
        let bar = Rect {
            x: cx - 40.0,
            y: cy - 40.0,
            width: 80.0,
            height: 80.0,
        };
        let slot = Rect {
            x: cx - 26.0,
            y: cy - 26.0,
            width: 52.0,
            height: 52.0,
        };
        paint_panel(
            ctx,
            &dokka_scene::Panel {
                bounds: slot,
                corner_radius: 12.0,
                border_width: 0.0,
                tint: theme.dock.placeholder,
                border: theme.dock.placeholder,
            },
        )?;
        paint_dot(
            ctx,
            &running_dot(&theme, bar, slot, DockPosition::Bottom, 1.0),
        )?;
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

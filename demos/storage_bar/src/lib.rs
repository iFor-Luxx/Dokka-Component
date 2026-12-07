//! Demo de la barra de almacenamiento con cuatro categorías.

use dokka_scene::{Color, Rect};
use dokka_storage_bar::{StorageSegment, storage_bar, storage_bar_height, storage_color};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, backdrop_color, paint_backdrop, paint_panel, run};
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
        let bounds = Rect {
            x: cx - 180.0,
            y: cy - storage_bar_height() / 2.0,
            width: 360.0,
            height: storage_bar_height(),
        };
        let segments: Vec<StorageSegment> = [0.32, 0.18, 0.12, 0.08]
            .into_iter()
            .enumerate()
            .map(|(index, fraction)| StorageSegment {
                fraction,
                color: storage_color(&theme, index),
            })
            .collect();
        for panel in storage_bar(&theme, bounds, &segments) {
            paint_panel(ctx, &panel)?;
        }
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

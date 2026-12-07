//! Demo del icono del dock: sin imagen muestra su cuadro neutro.

use std::sync::Arc;

use dokka_dock_icon::{dock_icon, dock_icon_side};
use dokka_icons::{explorer_icon, launchpad_icon};
use dokka_scene::{Color, IconImage, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, backdrop_color, paint_backdrop, paint_icon, run};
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
        let side = dock_icon_side();
        // Dos con imagen y uno sin ella, con el cuadro neutro.
        let images = [
            Some(explorer_icon(&theme.icons)),
            Some(launchpad_icon(&theme.icons)),
            None,
        ];
        for (index, drawing) in images.into_iter().enumerate() {
            let slot = Rect {
                x: cx - side * 2.0 + index as f32 * side * 1.5,
                y: cy - side / 2.0,
                width: side,
                height: side,
            };
            let image = drawing.map(|drawing| IconImage::Drawing(Arc::new(drawing)));
            paint_icon(ctx, &dock_icon(&theme, slot, image, 1.0))?;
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

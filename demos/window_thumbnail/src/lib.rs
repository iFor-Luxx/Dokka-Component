//! Demo de la miniatura de una ventana minimizada y su insignia.

use std::sync::Arc;

use dokka_icons::explorer_icon;
use dokka_scene::{Icon, IconImage, Rect};
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_icon, paint_thumbnail, run};
use dokka_window_thumbnail::window_thumbnail;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct Piece;

impl Demo for Piece {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let theme = dokka_theme::light();
        let slot = Rect {
            x: size.0 / 2.0 - 60.0,
            y: size.1 / 2.0 - 60.0,
            width: 120.0,
            height: 120.0,
        };
        let (thumbnail, badge) = window_thumbnail(1, slot);
        paint_thumbnail(ctx, &thumbnail)?;
        paint_icon(
            ctx,
            &Icon {
                x: badge.x,
                y: badge.y,
                side: badge.width,
                image: Some(IconImage::Drawing(Arc::new(explorer_icon(&theme.icons)))),
                placeholder: theme.dock.placeholder,
                placeholder_radius: 0.0,
            },
        )
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(Piece)
}

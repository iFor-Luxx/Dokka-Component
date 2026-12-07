//! Demo de la cabecera de página.

use std::sync::Arc;

use dokka_page_header::{PageHeader, page_header, page_header_height};
use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 468.0;

/// Fondo de la ventana de ajustes donde vive la pieza.
fn stage(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    size: (f32, f32),
) -> Result<(), JsValue> {
    paint_backdrop(ctx, size.0, size.1);
    paint_panel(
        ctx,
        &Panel {
            bounds: Rect {
                x: bounds.x - PAD,
                y: bounds.y - PAD,
                width: bounds.width + PAD * 2.0,
                height: bounds.height + PAD * 2.0,
            },
            corner_radius: 20.0,
            border_width: 1.0,
            tint: theme.settings.window,
            border: theme.settings.window_border,
        },
    )
}

struct HeaderDemo {
    theme: Theme,
}

impl Demo for HeaderDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let theme = &self.theme;
        let width = WIDTH.min(size.0 - PAD * 4.0);
        let bounds = Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - page_header_height()) / 2.0,
            width,
            height: page_header_height(),
        };
        stage(ctx, theme, bounds, size)?;
        let header = PageHeader {
            color: theme.settings.badge[0],
            glyph: Arc::new(dokka_icons::settings_general_icon(
                theme.settings.row_text_selected,
            )),
            title: "General",
            help: [
                "Ajustes generales de tu equipo:",
                "actualizaciones, almacenamiento y más.",
            ],
        };
        let parts = page_header(theme, bounds.x, bounds.y, width, &header);
        for panel in &parts.panels {
            paint_panel(ctx, panel)?;
        }
        paint_icon(ctx, &parts.icon)?;
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(HeaderDemo {
        theme: dokka_theme::light(),
    })
}

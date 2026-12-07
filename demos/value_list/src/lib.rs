//! Demo de la lista de valores.

use std::sync::Arc;

use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_value_list::{ValueRow, value_list, value_list_height};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 420.0;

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

struct ValueDemo {
    theme: Theme,
}

impl Demo for ValueDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let theme = &self.theme;
        let white = theme.settings.row_text_selected;
        let badge = |color: usize, drawing| Some((theme.settings.badge[color], Arc::new(drawing)));
        let rows = [
            ValueRow {
                label: "Aplicaciones",
                value: "64,2 GB",
                badge: badge(0, dokka_icons::storage_apps_icon(white)),
            },
            ValueRow {
                label: "Documentos",
                value: "21,7 GB",
                badge: badge(1, dokka_icons::storage_documents_icon(white)),
            },
            ValueRow {
                label: "Imágenes",
                value: "Calculando…",
                badge: badge(2, dokka_icons::storage_images_icon(white)),
            },
            ValueRow {
                label: "Procesador",
                value: "8 núcleos",
                badge: None,
            },
        ];
        let width = WIDTH.min(size.0 - PAD * 4.0);
        let height = value_list_height(rows.len());
        let bounds = Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - height) / 2.0,
            width,
            height,
        };
        stage(ctx, theme, bounds, size)?;
        let parts = value_list(theme, bounds.x, bounds.y, width, &rows);
        paint_panel(ctx, &parts.panel)?;
        for divider in &parts.dividers {
            paint_divider(ctx, divider);
        }
        for icon in &parts.icons {
            paint_icon(ctx, icon)?;
        }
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
    run(ValueDemo {
        theme: dokka_theme::light(),
    })
}

//! Demo de la lista de navegación: resalta la fila y la marca al pulsarla.

use std::sync::Arc;

use dokka_navigation_list::{
    NavigationRow, navigation_list, navigation_list_height, navigation_list_hit,
};
use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 420.0;
const LABELS: [&str; 3] = ["Acerca de este equipo", "Almacenamiento", "Fecha y hora"];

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

struct ListDemo {
    theme: Theme,
    hovered: Option<usize>,
    opened: Option<usize>,
}

impl ListDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        let width = WIDTH.min(size.0 - PAD * 4.0);
        let height = navigation_list_height(LABELS.len());
        Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - height) / 2.0,
            width,
            height,
        }
    }
}

impl Demo for ListDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let theme = &self.theme;
        let bounds = Self::bounds(size);
        stage(ctx, theme, bounds, size)?;
        let white = theme.settings.row_text_selected;
        let glyphs = [
            dokka_icons::general_about_icon(white),
            dokka_icons::general_storage_icon(white),
            dokka_icons::general_datetime_icon(white),
        ];
        let rows: Vec<NavigationRow<'_>> = LABELS
            .into_iter()
            .zip(glyphs)
            .zip([0, 3, 4])
            .map(|((label, glyph), color)| NavigationRow {
                label,
                color: theme.settings.badge[color],
                glyph: Arc::new(glyph),
            })
            .collect();
        let parts = navigation_list(theme, bounds.x, bounds.y, bounds.width, &rows, self.hovered);
        for panel in &parts.panels {
            paint_panel(ctx, panel)?;
        }
        for divider in &parts.dividers {
            paint_divider(ctx, divider);
        }
        for icon in &parts.icons {
            paint_icon(ctx, icon)?;
        }
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        if let Some(label) = self.opened.and_then(|row| LABELS.get(row)) {
            paint_text(
                ctx,
                &Text {
                    x: size.0 / 2.0,
                    center_y: bounds.y + bounds.height + PAD + 20.0,
                    content: format!("Abriste: {label}"),
                    size: 13.0,
                    is_bold: false,
                    color: theme.settings.card_text,
                    align: TextAlign::Center,
                },
            )?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        let under =
            |x, y| navigation_list_hit(bounds.x, bounds.y, bounds.width, LABELS.len(), x, y);
        let before = (self.hovered, self.opened);
        match input {
            Input::Move { x, y } => self.hovered = under(x, y),
            Input::Down { x, y } => self.opened = under(x, y).or(self.opened),
            Input::Leave => self.hovered = None,
            _ => {}
        }
        Response {
            redraw: before != (self.hovered, self.opened),
            pointer: self.hovered.is_some(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ListDemo {
        theme: dokka_theme::light(),
        hovered: None,
        opened: None,
    })
}

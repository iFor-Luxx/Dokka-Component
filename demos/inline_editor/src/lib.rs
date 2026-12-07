//! Demo de la casilla editable: se escribe, se aplica o se descarta.

use dokka_inline_editor::{EditorHit, inline_editor, inline_editor_height, inline_editor_hit};
use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 420.0;
const MAX_CHARACTERS: usize = 40;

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

struct EditorDemo {
    theme: Theme,
    saved: String,
    draft: String,
    hovered: bool,
}

impl EditorDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        let width = WIDTH.min(size.0 - PAD * 4.0);
        Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - inline_editor_height()) / 2.0,
            width,
            height: inline_editor_height(),
        }
    }
}

impl Demo for EditorDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let bounds = Self::bounds(size);
        stage(ctx, &self.theme, bounds, size)?;
        let parts = inline_editor(&self.theme, bounds.x, bounds.y, bounds.width, &self.draft);
        paint_panel(ctx, &parts.panel)?;
        for divider in &parts.dividers {
            paint_divider(ctx, divider);
        }
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        paint_text(
            ctx,
            &Text {
                x: size.0 / 2.0,
                center_y: bounds.y + bounds.height + PAD + 20.0,
                content: format!("Guardado: {}", self.saved),
                size: 13.0,
                is_bold: false,
                color: self.theme.settings.card_text,
                align: TextAlign::Center,
            },
        )
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        let under = |x, y| inline_editor_hit(bounds.x, bounds.y, bounds.width, x, y);
        let mut redraw = false;
        match input {
            Input::Move { x, y } => self.hovered = under(x, y).is_some(),
            Input::Down { x, y } => match under(x, y) {
                Some(EditorHit::Apply) => {
                    self.saved.clone_from(&self.draft);
                    redraw = true;
                }
                Some(EditorHit::Cancel) => {
                    self.draft.clone_from(&self.saved);
                    redraw = true;
                }
                _ => {}
            },
            Input::Key { key } => {
                let mut chars = key.chars();
                redraw = match (chars.next(), chars.next()) {
                    (Some(c), None)
                        if !c.is_control() && self.draft.chars().count() < MAX_CHARACTERS =>
                    {
                        self.draft.push(c);
                        true
                    }
                    _ if key == "Backspace" => self.draft.pop().is_some(),
                    _ => false,
                };
            }
            Input::Leave => self.hovered = false,
            _ => {}
        }
        Response {
            redraw,
            pointer: self.hovered,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(EditorDemo {
        theme: dokka_theme::light(),
        saved: "time.windows.com".to_owned(),
        draft: "time.windows.com".to_owned(),
        hovered: false,
    })
}

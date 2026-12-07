//! Demo del campo de búsqueda del Launchpad: pulsa para enfocar y escribe.
//!
//! Sus medidas escalan con la pantalla del Launchpad, así que se calculan sobre
//! una pantalla de 2560×1440 y se centran en la demo.

use std::sync::Arc;

use dokka_icons::search_field_icon;
use dokka_scene::{Drawing, Size};
use dokka_search_field::{
    SearchFieldProps, search_contains, search_cursor, search_label, search_magnifier, search_panel,
};
use dokka_theme::{Theme, launchpad};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_cursor, paint_glass, paint_icon, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const SCREEN: Size = Size {
    width: 2560.0,
    height: 1440.0,
};
/// Cada cuánto parpadea el cursor, en milisegundos.
const BLINK_MS: f64 = 530.0;
const MAX_CHARACTERS: usize = 32;

struct SearchDemo {
    theme: Theme,
    magnifier: Arc<Drawing>,
    query: String,
    focused: bool,
    cursor_visible: bool,
    last_blink: f64,
}

impl SearchDemo {
    fn props(&self) -> SearchFieldProps {
        SearchFieldProps {
            screen: SCREEN,
            query: self.query.clone(),
            focused: self.focused,
            cursor_visible: self.cursor_visible,
        }
    }

    fn offset(size: (f32, f32)) -> (f32, f32) {
        let middle =
            launchpad::search_top(SCREEN.height) + launchpad::search_height(SCREEN.height) / 2.0;
        (size.0 / 2.0 - SCREEN.width / 2.0, size.1 / 2.0 - middle)
    }
}

impl Demo for SearchDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (dx, dy) = Self::offset(size);
        ctx.translate(f64::from(dx), f64::from(dy))?;
        let props = self.props();
        paint_glass(ctx, &search_panel(&self.theme, &props))?;
        paint_icon(ctx, &search_magnifier(&self.theme, &props, &self.magnifier))?;
        paint_text(ctx, &search_label(&self.theme, &props))?;
        if self.focused {
            paint_cursor(ctx, &search_cursor(&self.theme, &props))?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (dx, dy) = Self::offset(size);
        let props = self.props();
        match input {
            Input::Down { x, y } => {
                self.focused = search_contains(&props, x - dx, y - dy);
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: self.focused,
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: search_contains(&props, x - dx, y - dy),
            },
            Input::Key { key } if self.focused => {
                let mut chars = key.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None)
                        if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS =>
                    {
                        self.query.push(c);
                    }
                    _ if key == "Backspace" => {
                        self.query.pop();
                    }
                    _ => return Response::default(),
                }
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        if !self.focused {
            return false;
        }
        if now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(SearchDemo {
        magnifier: Arc::new(search_field_icon(theme.launchpad.search_text)),
        theme,
        query: String::new(),
        focused: false,
        cursor_visible: true,
        last_blink: 0.0,
    })
}

//! Demo del campo de texto: pulsa y escribe. Arrastra para seleccionar, doble
//! clic o Ctrl+A para todo, Escape para soltar el foco.

mod keys;
mod paint;

use dokka_scene::Rect;
use dokka_text_field::{TextEdit, TextFieldHit, text_field_hit, text_field_index};
use dokka_web_canvas::{Demo, Input, Response, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 280.0;
const HEIGHT: f32 = 36.0;
const DEMO_HEIGHT: f32 = 220.0;
/// Cada cuánto parpadea el cursor y cuánto vale como doble clic, en milisegundos.
const BLINK_MS: f64 = 530.0;
const DOUBLE_MS: f64 = 400.0;

#[derive(Default)]
struct FieldDemo {
    edit: TextEdit,
    focused: bool,
    selecting: bool,
    caret_visible: bool,
    last_blink: f64,
    now: f64,
    last_press: Option<f64>,
    /// El lienzo, para medir texto al pulsar.
    context: Option<CanvasRenderingContext2d>,
}

fn bounds(size: (f32, f32)) -> Rect {
    let width = WIDTH.min(size.0 - 32.0);
    Rect {
        x: (size.0 - width) / 2.0,
        y: (size.1 - HEIGHT) / 2.0,
        width,
        height: HEIGHT,
    }
}

const REDRAW: Response = Response {
    redraw: true,
    pointer: false,
};

impl FieldDemo {
    /// El cursor se ve fijo justo después de cada acción.
    fn wake_caret(&mut self) {
        self.caret_visible = true;
        self.last_blink = self.now;
    }

    fn index_at(&self, size: (f32, f32), x: f32) -> usize {
        let measure = |text: &str| paint::measure(self.context.as_ref(), text);
        text_field_index(bounds(size), &self.edit, x, &measure)
    }

    fn press(&mut self, size: (f32, f32), x: f32, y: f32) {
        let hit = text_field_hit(bounds(size), &self.edit, x, y);
        self.focused = hit.is_some();
        match hit {
            Some(TextFieldHit::Clear) => self.edit.clear(),
            Some(TextFieldHit::Text) => {
                let double = self
                    .last_press
                    .is_some_and(|before| self.now - before < DOUBLE_MS);
                if double {
                    self.edit.select_all();
                } else {
                    let index = self.index_at(size, x);
                    self.edit.place(index, false);
                    self.selecting = true;
                }
                self.last_press = Some(self.now);
            }
            None => {}
        }
        self.wake_caret();
    }
}

impl Demo for FieldDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(DEMO_HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.context = Some(ctx.clone());
        let caret = self.caret_visible;
        paint::paint(ctx, size, bounds(size), &self.edit, self.focused, caret)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } => {
                self.press(size, x, y);
                REDRAW
            }
            Input::Move { x, y } => {
                if self.selecting {
                    let index = self.index_at(size, x);
                    self.edit.place(index, true);
                }
                let hit = text_field_hit(bounds(size), &self.edit, x, y);
                Response {
                    redraw: self.selecting,
                    pointer: hit == Some(TextFieldHit::Clear),
                }
            }
            Input::Up { .. } | Input::Leave => {
                self.selecting = false;
                Response::default()
            }
            Input::Key { key } if self.focused => {
                if key == "Escape" {
                    self.focused = false;
                } else if !keys::apply(&mut self.edit, &key) {
                    return Response::default();
                }
                self.wake_caret();
                REDRAW
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.now = now_ms;
        if !self.focused || now_ms - self.last_blink < BLINK_MS {
            return false;
        }
        self.last_blink = now_ms;
        self.caret_visible = !self.caret_visible;
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(FieldDemo::default())
}

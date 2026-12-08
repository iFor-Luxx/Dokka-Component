//! Demo de la casilla, con una en cada estado, y de los botones de opción. Al
//! pulsar una casilla pasa al estado siguiente. Con el teclado: flechas para
//! moverse y Espacio para marcar.

use dokka_checkbox::{CheckState, checkbox, checkbox_hit, radio_button};
use dokka_scene::{Color, Icon, Panel, Rect, Text};
use dokka_theme::{Theme, installer as measures};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_text, run, site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const OPTIONS: [&str; 3] = ["Automático", "Claro", "Oscuro"];
/// Ancho del bloque y aproximado de los textos, para centrar y pulsar.
const WIDTH: f32 = 100.0;
const TEXT_WIDTH: f32 = 80.0;
/// Las dos formas muestran tres filas.
const ROWS: usize = 3;

struct CheckboxDemo {
    theme: Theme,
    dark: bool,
    radio: bool,
    boxes: [CheckState; 3],
    option: usize,
    /// Fila marcada con el teclado; se le dibuja el anillo de foco.
    focus: Option<usize>,
}

fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.installer.text = Color::rgba(255, 255, 255, 235);
    }
    theme
}

impl CheckboxDemo {
    /// Borde izquierdo y centro de la fila.
    fn place(size: (f32, f32), row: usize) -> (f32, f32) {
        let top = size.1 / 2.0 - ROWS as f32 * measures::CHECK_ROW / 2.0;
        (
            ((size.0 - WIDTH) / 2.0).round(),
            (top + (row as f32 + 0.5) * measures::CHECK_ROW).round(),
        )
    }

    fn parts(&self, row: usize, x: f32, y: f32) -> (Panel, Option<Icon>, Text) {
        let theme = &self.theme;
        let row = row.min(ROWS - 1);
        if self.radio {
            return radio_button(theme, x, y, OPTIONS[row], row == self.option);
        }
        let state = self.boxes[row];
        let label = match state {
            CheckState::Off => "Sin marcar",
            CheckState::On => "Marcada",
            CheckState::Mixed => "Mixta",
        };
        checkbox(theme, x, y, label, state)
    }

    fn row_at(size: (f32, f32), px: f32, py: f32) -> Option<usize> {
        (0..ROWS).find(|&row| {
            let (x, y) = Self::place(size, row);
            checkbox_hit(x, y, TEXT_WIDTH, px, py)
        })
    }

    fn press(&mut self, row: usize) {
        let row = row.min(ROWS - 1);
        if self.radio {
            self.option = row;
            return;
        }
        self.boxes[row] = match self.boxes[row] {
            CheckState::Off => CheckState::On,
            CheckState::On => CheckState::Mixed,
            CheckState::Mixed => CheckState::Off,
        };
    }
}

/// Anillo azul alrededor del control que tiene el foco.
fn focus_ring(control: Panel) -> Panel {
    let out = 3.0;
    let bounds = control.bounds;
    Panel {
        bounds: Rect {
            x: bounds.x - out,
            y: bounds.y - out,
            width: bounds.width + out * 2.0,
            height: bounds.height + out * 2.0,
        },
        corner_radius: control.corner_radius + out,
        border_width: 2.5,
        tint: Color::rgba(0, 0, 0, 0),
        border: Color::rgba(10, 141, 255, 120),
    }
}

impl Demo for CheckboxDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(180.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = theme(self.dark);
        }
        paint_backdrop(ctx, size.0, size.1);
        for row in 0..ROWS {
            let (x, y) = Self::place(size, row);
            let (control, mark, text) = self.parts(row, x, y);
            paint_panel(ctx, &control)?;
            if let Some(mark) = &mark {
                paint_icon(ctx, mark)?;
            }
            paint_text(ctx, &text)?;
            if self.focus == Some(row) {
                paint_panel(ctx, &focus_ring(control))?;
            }
        }
        Ok(())
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.radio = match id {
            "cuadrado" => false,
            "circular" => true,
            _ => return false,
        };
        self.focus = None;
        true
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: Self::row_at(size, x, y).is_some(),
            },
            Input::Down { x, y } => {
                let hit = Self::row_at(size, x, y);
                let had_focus = self.focus.take().is_some();
                if let Some(row) = hit {
                    self.press(row);
                }
                Response {
                    redraw: hit.is_some() || had_focus,
                    pointer: hit.is_some(),
                }
            }
            Input::Key { key } => {
                match (key.as_str(), self.focus) {
                    ("ArrowDown", focus) => {
                        self.focus = Some(focus.map_or(0, |row| (row + 1) % ROWS));
                    }
                    ("ArrowUp", focus) => {
                        let last = ROWS - 1;
                        self.focus = Some(focus.map_or(last, |row| (row + last) % ROWS));
                    }
                    (" " | "Enter", Some(row)) => self.press(row),
                    _ => return Response::default(),
                }
                // En un grupo de opciones, moverse ya elige.
                if self.radio
                    && let Some(row) = self.focus
                {
                    self.press(row);
                }
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let dark = site_is_dark();
    run(CheckboxDemo {
        theme: theme(dark),
        dark,
        radio: false,
        boxes: [CheckState::Off, CheckState::On, CheckState::Mixed],
        option: 0,
        focus: None,
    })
}

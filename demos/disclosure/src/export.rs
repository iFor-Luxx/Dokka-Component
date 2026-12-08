//! El triángulo: las opciones avanzadas de una ventana de exportar, que crece
//! con ellas.

use dokka_checkbox::{CheckState, checkbox};
use dokka_disclosure::{Glide, disclosure_triangle};
use dokka_scene::{Color, Rect, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Input, Response, clip_rounded, contains, paint_icon, paint_panel, paint_text,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{FULL, capsule, fill, frame, text};

const OPTIONS: [&str; 4] = [
    "Incluir comentarios",
    "Reducir el tamaño de las imágenes",
    "Proteger con contraseña",
    "Abrir al terminar",
];
const ROW: f32 = 28.0;
const EXTRA: f32 = ROW * 4.0 + 12.0;
const BASE: f32 = 212.0;
const WIDTH: f32 = 420.0;

pub(crate) struct Export {
    open: bool,
    shown: Glide,
    checked: [bool; 4],
}

impl Default for Export {
    fn default() -> Self {
        Self {
            open: false,
            shown: Glide::at(0.0),
            checked: [true, false, false, true],
        }
    }
}

/// La ventana crece hacia abajo desde el mismo borde de arriba.
fn window_at(size: (f32, f32), open: f32) -> Rect {
    let width = WIDTH.min(size.0 - 24.0);
    Rect {
        x: ((size.0 - width) / 2.0).round(),
        y: ((size.1 - BASE - EXTRA) / 2.0).round(),
        width,
        height: BASE + EXTRA * open,
    }
}

fn triangle(window: Rect) -> Rect {
    Rect {
        x: window.x + 32.0,
        y: window.y + 114.0,
        width: 180.0,
        height: 28.0,
    }
}

fn option(window: Rect, row: usize) -> Rect {
    Rect {
        x: window.x + 52.0,
        y: window.y + 146.0 + ROW * row as f32,
        width: 280.0,
        height: ROW,
    }
}

impl Export {
    fn progress(&self) -> f32 {
        (self.shown.value() / FULL).clamp(0.0, 1.0)
    }

    fn toggle(&mut self) {
        self.open = !self.open;
        self.shown.set_target(if self.open { FULL } else { 0.0 });
    }

    pub(crate) fn tick(&mut self, seconds: f32) -> bool {
        let target = if self.open { FULL } else { 0.0 };
        let pending = self.shown.value() != target;
        self.shown.tick(seconds) || pending
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let window = window_at(size, self.progress());
        let open = self.open;
        let row =
            |x, y| (0..OPTIONS.len()).find(|row| open && contains(&option(window, *row), x, y));
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                pointer = contains(&triangle(window), x, y) || row(x, y).is_some();
                false
            }
            Input::Down { x, y } => {
                if contains(&triangle(window), x, y) {
                    self.toggle();
                    true
                } else if let Some(checked) = row(x, y).and_then(|r| self.checked.get_mut(r)) {
                    *checked = !*checked;
                    true
                } else {
                    false
                }
            }
            Input::Key { key } if matches!(&*key, "Enter" | " ") => {
                self.toggle();
                true
            }
            _ => false,
        };
        Response { redraw, pointer }
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let progress = self.progress();
        let window = window_at(size, progress);
        frame(ctx, theme, window, "Exportar")?;
        let soft = Color {
            alpha: 140,
            ..theme.settings.row_text
        };
        let middle = window.y + 86.0;
        text(
            ctx,
            (window.x + 32.0, middle),
            "Formato",
            soft,
            TextAlign::Left,
        )?;
        let format = Rect {
            x: window.x + window.width - 142.0,
            y: middle - 14.0,
            width: 110.0,
            height: 28.0,
        };
        capsule(ctx, theme, format, "PDF", false)?;
        let area = triangle(window);
        let (arrow, label) = disclosure_triangle(
            theme,
            area.x,
            area.y + area.height / 2.0,
            "Opciones avanzadas",
            progress,
        );
        paint_icon(ctx, &arrow)?;
        paint_text(ctx, &label)?;

        // Las casillas asoman según se abre.
        let revealed = Rect {
            x: window.x,
            y: window.y + 146.0,
            width: window.width,
            height: EXTRA * progress,
        };
        ctx.save();
        let painted = clip_rounded(ctx, revealed, 0.0).and_then(|()| {
            for (row, (name, checked)) in OPTIONS.iter().zip(self.checked).enumerate() {
                let area = option(window, row);
                let state = CheckState::from(checked);
                let (panel, mark, label) = checkbox(theme, area.x, area.y + ROW / 2.0, name, state);
                paint_panel(ctx, &panel)?;
                if let Some(mark) = mark {
                    paint_icon(ctx, &mark)?;
                }
                paint_text(ctx, &label)?;
            }
            Ok(())
        });
        ctx.restore();
        painted?;

        let bottom = window.y + window.height - 46.0;
        let line = Rect {
            x: window.x + 20.0,
            y: bottom - 14.0,
            width: window.width - 40.0,
            height: 1.0,
        };
        fill(ctx, line, 0.0, theme.settings.divider)?;
        let button = |right: f32| Rect {
            x: window.x + window.width - right - 92.0,
            y: bottom,
            width: 92.0,
            height: 28.0,
        };
        capsule(ctx, theme, button(118.0), "Cancelar", false)?;
        capsule(ctx, theme, button(18.0), "Exportar", true)
    }
}

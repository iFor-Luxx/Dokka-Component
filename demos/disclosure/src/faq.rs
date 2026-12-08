//! Los grupos: preguntas que se abren cada una por su título.

use dokka_disclosure::{GROUP_HEADER, Glide, disclosure_group};
use dokka_scene::{Color, Rect, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Input, Response, clip_rounded, contains, paint_icon, paint_panel, paint_text,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{FULL, frame, text};

const GROUPS: [(&str, [&str; 2]); 3] = [
    (
        "¿Dónde se guardan mis archivos?",
        [
            "En la carpeta Documentos de este equipo.",
            "Puedes cambiarla desde Ajustes.",
        ],
    ),
    (
        "¿Puedo usarlo sin conexión?",
        [
            "Sí. Todo funciona sin internet y se",
            "sincroniza cuando vuelves a conectarte.",
        ],
    ),
    (
        "¿Cómo recupero algo borrado?",
        [
            "Lo borrado queda 30 días en la papelera.",
            "Ábrela y elige Restaurar.",
        ],
    ),
];
const INNER: f32 = 58.0;
const GAP: f32 = 10.0;
const WIDTH: f32 = 440.0;

pub(crate) struct Faq {
    open: [bool; 3],
    shown: [Glide; 3],
}

impl Default for Faq {
    fn default() -> Self {
        Self {
            open: [true, false, false],
            shown: [Glide::at(FULL), Glide::at(0.0), Glide::at(0.0)],
        }
    }
}

/// El alto de la ventana con `inside` de contenido abierto en total.
fn height(inside: f32) -> f32 {
    62.0 + 3.0 * GROUP_HEADER + inside + 2.0 * GAP + 22.0
}

impl Faq {
    fn progress(&self, index: usize) -> f32 {
        self.shown
            .get(index)
            .map_or(0.0, |glide| (glide.value() / FULL).clamp(0.0, 1.0))
    }

    /// Crece hacia abajo con lo abierto, sin mover el borde de arriba.
    fn window_at(&self, size: (f32, f32)) -> Rect {
        let width = WIDTH.min(size.0 - 24.0);
        let inside: f32 = (0..GROUPS.len()).map(|i| INNER * self.progress(i)).sum();
        Rect {
            x: ((size.0 - width) / 2.0).round(),
            y: ((size.1 - height(3.0 * INNER)) / 2.0).round(),
            width,
            height: height(inside),
        }
    }

    /// La zona del título de cada grupo, según lo que ocupan los de arriba.
    fn headers(&self, size: (f32, f32)) -> [Rect; 3] {
        let window = self.window_at(size);
        let mut y = window.y + 62.0;
        std::array::from_fn(|index| {
            let area = Rect {
                x: window.x + 20.0,
                y,
                width: window.width - 40.0,
                height: GROUP_HEADER,
            };
            y += GROUP_HEADER + INNER * self.progress(index) + GAP;
            area
        })
    }

    fn toggle(&mut self, index: usize) {
        let (Some(open), Some(shown)) = (self.open.get_mut(index), self.shown.get_mut(index))
        else {
            return;
        };
        *open = !*open;
        shown.set_target(if *open { FULL } else { 0.0 });
    }

    pub(crate) fn tick(&mut self, seconds: f32) -> bool {
        let mut moving = false;
        for (glide, open) in self.shown.iter_mut().zip(self.open) {
            let target = if open { FULL } else { 0.0 };
            let pending = glide.value() != target;
            moving |= glide.tick(seconds) || pending;
        }
        moving
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let headers = self.headers(size);
        let at = |x, y| headers.iter().position(|area| contains(area, x, y));
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                pointer = at(x, y).is_some();
                false
            }
            Input::Down { x, y } => at(x, y).map(|index| self.toggle(index)).is_some(),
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
        frame(ctx, theme, self.window_at(size), "Preguntas frecuentes")?;
        let soft = Color {
            alpha: 165,
            ..theme.settings.row_text
        };
        let headers = self.headers(size);
        for (index, ((title, lines), header)) in GROUPS.iter().zip(headers).enumerate() {
            let parts = disclosure_group(
                theme,
                (header.x, header.y),
                header.width,
                title,
                INNER,
                self.progress(index),
            );
            paint_panel(ctx, &parts.card)?;
            paint_text(ctx, &parts.title)?;
            paint_icon(ctx, &parts.arrow)?;
            if let Some(divider) = &parts.divider {
                paint_panel(ctx, divider)?;
            }
            ctx.save();
            let painted = clip_rounded(ctx, parts.content, 0.0).and_then(|()| {
                for (line, content) in lines.iter().enumerate() {
                    let at = (header.x + 14.0, parts.content.y + 20.0 + 18.0 * line as f32);
                    text(ctx, at, content, soft, TextAlign::Left)?;
                }
                Ok(())
            });
            ctx.restore();
            painted?;
        }
        Ok(())
    }
}

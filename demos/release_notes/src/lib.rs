//! Demo de la tarjeta de novedades: usa la rueda para desplazarte.

use dokka_model::NoteLine;
use dokka_release_notes::{release_notes, release_notes_max_scroll, release_notes_scroll_step};
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_panel, paint_text, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

fn notes() -> Vec<NoteLine> {
    let mut notes = vec![NoteLine::Heading("Novedades".to_owned())];
    notes.extend(
        [
            "Nuevo selector de idioma",
            "El buscador responde antes",
            "Iconos más nítidos",
            "Menos memoria en reposo",
        ]
        .map(|line| NoteLine::Item(line.to_owned())),
    );
    notes.push(NoteLine::Heading("Correcciones".to_owned()));
    notes.extend(
        [
            "El calendario ya recuerda el mes",
            "Arreglado el volumen al silenciar",
            "La ventana no se corta en pantallas pequeñas",
        ]
        .map(|line| NoteLine::Item(line.to_owned())),
    );
    notes
}

struct NotesDemo {
    theme: Theme,
    scroll: f32,
}

impl NotesDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        let width = (size.0 - 32.0).min(440.0);
        Rect {
            x: (size.0 - width) / 2.0,
            y: 30.0,
            width,
            height: size.1 - 60.0,
        }
    }
}

impl Demo for NotesDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(260.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (panel, texts) =
            release_notes(&self.theme, Self::bounds(size), &notes(), None, self.scroll);
        paint_panel(ctx, &panel)?;
        for text in &texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let Input::Wheel { delta, .. } = input else {
            return Response::default();
        };
        let before = self.scroll;
        let max = release_notes_max_scroll(Self::bounds(size), &notes());
        self.scroll = (before + delta.signum() * release_notes_scroll_step()).clamp(0.0, max);
        Response {
            redraw: before != self.scroll,
            pointer: false,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(NotesDemo {
        theme: dokka_theme::light(),
        scroll: 0.0,
    })
}

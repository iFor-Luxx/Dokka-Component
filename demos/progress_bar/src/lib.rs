//! Demo de los indicadores de progreso: la barra, el aro y el giratorio se
//! mueven sin parar, como cuando no se sabe cuánto falta.

use dokka_progress_bar::{
    progress_bar_busy, progress_bar_size, progress_circle_busy, progress_spinner,
};
use dokka_scene::{Rect, Size};
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{
    Demo, Input, Response, centered, paint_backdrop, paint_icon, paint_panel, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const CIRCLE_SIDE: f32 = 72.0;
const SPINNER_SIDE: f32 = 40.0;

/// Qué indicador se muestra.
#[derive(Clone, Copy)]
enum View {
    Bar,
    Circle,
    Spinner,
}

struct ProgressDemo {
    theme: SiteTheme,
    view: View,
    /// Segundos que lleva moviéndose.
    seconds: f32,
}

fn square(side: f32, size: (f32, f32)) -> Rect {
    centered(
        Size {
            width: side,
            height: side,
        },
        size,
    )
}

impl Demo for ProgressDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        paint_backdrop(ctx, size.0, size.1);
        match self.view {
            View::Bar => {
                let bar = centered(progress_bar_size(), size);
                for panel in progress_bar_busy(&self.theme, bar, self.seconds) {
                    paint_panel(ctx, &panel)?;
                }
            }
            View::Circle => {
                let ring = square(CIRCLE_SIDE, size);
                paint_icon(ctx, &progress_circle_busy(&self.theme, ring, self.seconds))?;
            }
            View::Spinner => {
                let area = square(SPINNER_SIDE, size);
                paint_icon(ctx, &progress_spinner(&self.theme, area, self.seconds))?;
            }
        }
        Ok(())
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.seconds = (now_ms / 1000.0) as f32;
        true
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.view = match id {
            "barra" => View::Bar,
            "circular" => View::Circle,
            "macos" => View::Spinner,
            _ => return false,
        };
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ProgressDemo {
        theme: SiteTheme::new(),
        view: View::Bar,
        seconds: 0.0,
    })
}

//! Demo del panel de apps en segundo plano: pasa el cursor por las filas.

use dokka_background_panel::{
    BackgroundApp, BackgroundHit, background_hit, background_panel, background_size,
};
use dokka_model::TrayItemId;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct BackgroundDemo {
    theme: Theme,
    apps: Vec<BackgroundApp>,
    highlighted: Option<BackgroundHit>,
}

impl BackgroundDemo {
    fn bounds(&self, size: (f32, f32)) -> dokka_scene::Rect {
        centered(background_size(self.apps.len()), size)
    }
}

impl Demo for BackgroundDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let overlay =
            background_panel(&self.theme, self.bounds(size), &self.apps, self.highlighted);
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => {
                let hit = background_hit(self.bounds(size), x, y, &self.apps);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Leave => Response {
                redraw: self.highlighted.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let names = ["Discord", "Steam", "OneDrive", "Spotify"];
    run(BackgroundDemo {
        theme: dokka_theme::light(),
        apps: names
            .iter()
            .enumerate()
            .map(|(i, name)| BackgroundApp::new(TrayItemId(i as u64), *name, None))
            .collect(),
        highlighted: None,
    })
}

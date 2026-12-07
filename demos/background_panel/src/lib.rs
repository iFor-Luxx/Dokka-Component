//! Demo del panel de apps en segundo plano: pasa el cursor por las filas.

use dokka_background_panel::{
    BackgroundApp, BackgroundHit, background_hit, background_panel, background_size,
};
use dokka_model::TrayItemId;
use dokka_scene::Bitmap;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, load_bitmap, paint_overlay, run};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Iconos que van llegando (el SVG se descarga y rasteriza de forma asíncrona).
type Loaded = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

struct BackgroundDemo {
    theme: Theme,
    apps: Vec<BackgroundApp>,
    loaded: Loaded,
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

    fn tick(&mut self, _now_ms: f64) -> bool {
        let loaded = self.loaded.borrow();
        let mut waiting = false;
        for (app, icon) in self.apps.iter_mut().zip(loaded.iter()) {
            match icon {
                Some(bitmap) if app.icon.is_none() => app.icon = Some(Arc::clone(bitmap)),
                None => waiting = true,
                _ => {}
            }
        }
        waiting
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
    // Nombre para mostrar y archivo del logo (SVG en `public/demos/iconos/`).
    let apps = [
        ("Discord", "discord"),
        ("Steam", "steam"),
        ("OneDrive", "microsoft-onedrive"),
        ("Spotify", "spotify"),
    ];
    let loaded: Loaded = Rc::new(RefCell::new(vec![None; apps.len()]));
    for (index, (_, file)) in apps.iter().enumerate() {
        let loaded = Rc::clone(&loaded);
        load_bitmap(&format!("../iconos/{file}.svg"), 128, move |bitmap| {
            if let Some(slot) = loaded.borrow_mut().get_mut(index) {
                *slot = Some(bitmap);
            }
        })?;
    }
    run(BackgroundDemo {
        theme: dokka_theme::light(),
        apps: apps
            .iter()
            .enumerate()
            .map(|(i, (name, _))| BackgroundApp::new(TrayItemId(i as u64), *name, None))
            .collect(),
        loaded,
        highlighted: None,
    })
}

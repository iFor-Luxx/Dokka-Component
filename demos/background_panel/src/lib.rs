//! Demo de las apps en segundo plano: abre una o sal de ella con su X.

mod glass;

use dokka_background_panel::{
    BackgroundApp, BackgroundHit, background_hit, background_next, background_panel,
    background_size,
};
use dokka_liquid::Glide;
use dokka_model::TrayItemId;
use dokka_scene::{Bitmap, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, load_bitmap, paint_text, paint_wallpaper, run, site_is_dark,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Nombre para mostrar y archivo del logo (SVG en `public/demos/iconos/`).
const APPS: [(&str, &str); 4] = [
    ("Discord", "discord"),
    ("Steam", "steam"),
    ("OneDrive", "microsoft-onedrive"),
    ("Spotify", "spotify"),
];
/// Segundos que se ve el aviso de que se abre una app.
const NOTICE_SECONDS: f32 = 1.6;
/// Del borde de abajo del menú al aviso.
const NOTICE_GAP: f32 = 26.0;

/// Iconos que van llegando (el SVG se descarga y rasteriza de forma asíncrona).
type Loaded = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

struct BackgroundDemo {
    theme: Theme,
    dark: bool,
    apps: Vec<BackgroundApp>,
    loaded: Loaded,
    highlighted: Option<BackgroundHit>,
    height: Glide,
    /// Qué se está abriendo y cuánto le queda al aviso.
    notice: Option<(String, f32)>,
    last_frame: Option<f64>,
}

fn all_apps(loaded: &Loaded) -> Vec<BackgroundApp> {
    let loaded = loaded.borrow();
    APPS.iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let icon = loaded.get(i).and_then(Clone::clone);
            BackgroundApp::new(TrayItemId(i as u64), *name, icon)
        })
        .collect()
}

impl BackgroundDemo {
    /// Centrado según el alto que lleva en este momento.
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let wanted = background_size(self.apps.len());
        Rect {
            x: (size.0 - wanted.width) / 2.0,
            y: (size.1 - self.height.value()) / 2.0,
            width: wanted.width,
            height: wanted.height,
        }
    }

    fn choose(&mut self, hit: BackgroundHit) {
        match hit {
            BackgroundHit::Row(id) => {
                if let Some(app) = self.apps.iter().find(|app| app.id == id) {
                    self.notice = Some((format!("Abriendo {}…", app.name), NOTICE_SECONDS));
                    self.last_frame = None;
                }
            }
            BackgroundHit::Quit(id) => {
                self.apps.retain(|app| app.id != id);
                self.highlighted = None;
                self.height
                    .set_target(background_size(self.apps.len()).height);
            }
        }
    }

    fn restore(&mut self) {
        self.apps = all_apps(&self.loaded);
        self.height
            .set_target(background_size(self.apps.len()).height);
    }
}

impl Demo for BackgroundDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let bounds = self.bounds(size);
        let overlay = background_panel(&self.theme, bounds, &self.apps, self.highlighted);
        glass::paint(ctx, overlay, self.height.value())?;
        let message = match &self.notice {
            Some((message, _)) => message.clone(),
            None if self.apps.is_empty() => "Pulsa para volver a abrirlas.".to_owned(),
            None => return Ok(()),
        };
        paint_text(
            ctx,
            &Text {
                x: size.0 / 2.0,
                center_y: bounds.y + self.height.value() + NOTICE_GAP,
                content: message,
                size: 13.0,
                is_bold: false,
                color: self.theme.tray.text,
                align: TextAlign::Center,
            },
        )
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        self.last_frame = Some(now_ms);
        let mut waiting = false;
        {
            let loaded = self.loaded.borrow();
            for app in &mut self.apps {
                match loaded.get(app.id.0 as usize) {
                    Some(Some(bitmap)) if app.icon.is_none() => {
                        app.icon = Some(Arc::clone(bitmap));
                        waiting = true;
                    }
                    Some(None) => waiting = true,
                    _ => {}
                }
            }
        }
        if let Some((_, left)) = &mut self.notice {
            *left -= seconds;
            waiting = true;
            if *left <= 0.0 {
                self.notice = None;
            }
        }
        self.height.tick(seconds) || waiting
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let redraw = Response {
            redraw: true,
            pointer: true,
        };
        match input {
            Input::Move { x, y } => {
                let hit = background_hit(bounds, x, y, &self.apps);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some() || self.apps.is_empty(),
                }
            }
            Input::Down { x, y } => {
                if self.apps.is_empty() {
                    self.restore();
                    return redraw;
                }
                match background_hit(bounds, x, y, &self.apps) {
                    Some(hit) => {
                        self.choose(hit);
                        redraw
                    }
                    None => Response::default(),
                }
            }
            Input::Leave => Response {
                redraw: self.highlighted.take().is_some(),
                pointer: false,
            },
            Input::Key { key } => {
                match (key.as_str(), self.highlighted) {
                    ("ArrowDown", current) => {
                        self.highlighted = background_next(&self.apps, current, 1);
                    }
                    ("ArrowUp", current) => {
                        self.highlighted = background_next(&self.apps, current, -1);
                    }
                    ("Enter" | " ", _) if self.apps.is_empty() => self.restore(),
                    ("Enter" | " ", Some(hit)) => self.choose(hit),
                    ("Delete", Some(BackgroundHit::Row(id) | BackgroundHit::Quit(id))) => {
                        self.choose(BackgroundHit::Quit(id));
                    }
                    _ => return Response::default(),
                }
                redraw
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let loaded: Loaded = Rc::new(RefCell::new(vec![None; APPS.len()]));
    for (index, (_, file)) in APPS.iter().enumerate() {
        let loaded = Rc::clone(&loaded);
        load_bitmap(&format!("../iconos/{file}.svg"), 128, move |bitmap| {
            if let Some(slot) = loaded.borrow_mut().get_mut(index) {
                *slot = Some(bitmap);
            }
        })?;
    }
    let dark = site_is_dark();
    let apps = all_apps(&loaded);
    run(BackgroundDemo {
        theme: glass::theme(dark),
        dark,
        height: Glide::at(background_size(apps.len()).height),
        apps,
        loaded,
        highlighted: None,
        notice: None,
        last_frame: None,
    })
}

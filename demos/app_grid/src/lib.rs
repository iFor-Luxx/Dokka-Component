//! Demo de la cuadrícula del Launchpad: pasa el cursor por las apps.

use dokka_app_grid::{
    AppGridItem, AppGridProps, app_at, app_highlight, app_icons, app_texts, empty_label,
};
use dokka_scene::{Bitmap, IconImage, Size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, load_bitmap, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Nombre para mostrar y archivo del logo (SVG en `public/demos/iconos/`).
const APPS: [(&str, &str); 14] = [
    ("Discord", "discord"),
    ("Steam", "steam"),
    ("Spotify", "spotify"),
    ("Figma", "figma"),
    ("Chrome", "google-chrome"),
    ("Firefox", "firefox"),
    ("VS Code", "visual-studio-code"),
    ("Telegram", "telegram"),
    ("Twitch", "twitch"),
    ("OBS Studio", "obs-studio"),
    ("Blender", "blender"),
    ("VLC", "vlc"),
    ("Dropbox", "dropbox"),
    ("Zoom", "zoom"),
];

/// Iconos que van llegando (el SVG se descarga y rasteriza de forma asíncrona).
type Loaded = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

struct GridDemo {
    theme: Theme,
    loaded: Loaded,
    highlighted: Option<usize>,
}

impl GridDemo {
    fn props(&self, size: (f32, f32)) -> AppGridProps {
        AppGridProps {
            apps: APPS
                .iter()
                .zip(self.loaded.borrow().iter())
                .map(|((name, _), icon)| AppGridItem {
                    name: (*name).to_string(),
                    image: icon
                        .as_ref()
                        .map(|bitmap| IconImage::Pixels(Arc::clone(bitmap))),
                })
                .collect(),
            highlighted: self.highlighted,
            screen: Size {
                width: size.0,
                height: size.1,
            },
        }
    }
}

impl Demo for GridDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let props = self.props(size);
        if props.highlighted.is_some() {
            paint_panel(ctx, &app_highlight(&self.theme, &props))?;
        }
        for icon in app_icons(&self.theme, &props) {
            paint_icon(ctx, &icon)?;
        }
        for text in app_texts(&self.theme, &props) {
            paint_text(ctx, &text)?;
        }
        if props.apps.is_empty() {
            paint_text(ctx, &empty_label(&self.theme, props.screen))?;
        }
        Ok(())
    }

    fn tick(&mut self, _now_ms: f64) -> bool {
        self.loaded.borrow().iter().any(Option::is_none)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => {
                let hit = app_at(&self.props(size), x, y);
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
    let loaded: Loaded = Rc::new(RefCell::new(vec![None; APPS.len()]));
    for (index, (_, file)) in APPS.iter().enumerate() {
        let loaded = Rc::clone(&loaded);
        load_bitmap(&format!("../iconos/{file}.svg"), 128, move |bitmap| {
            if let Some(slot) = loaded.borrow_mut().get_mut(index) {
                *slot = Some(bitmap);
            }
        })?;
    }
    run(GridDemo {
        theme: dokka_theme::light(),
        loaded,
        highlighted: None,
    })
}

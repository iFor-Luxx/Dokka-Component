//! Demo del panel de idioma: elige un idioma para marcarlo como activo.

use dokka_language_panel::{
    LanguageEntry, LanguageHit, LanguageIcons, language_hit, language_panel, language_size,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct LanguageDemo {
    theme: Theme,
    icons: LanguageIcons,
    languages: Vec<LanguageEntry>,
    highlighted: Option<LanguageHit>,
}

impl LanguageDemo {
    fn bounds(&self, size: (f32, f32)) -> dokka_scene::Rect {
        centered(language_size(&self.languages), size)
    }
}

impl Demo for LanguageDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let overlay = language_panel(
            &self.theme,
            &self.icons,
            self.bounds(size),
            &self.languages,
            self.highlighted,
        );
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        match input {
            Input::Move { x, y } => {
                let hit = language_hit(bounds, x, y, &self.languages);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Down { x, y } => {
                if let Some(LanguageHit::Language(id)) = language_hit(bounds, x, y, &self.languages)
                {
                    for entry in &mut self.languages {
                        entry.is_active = entry.id == id;
                    }
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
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
    let theme = dokka_theme::light();
    let entry = |id: u64, name: &str, is_active: bool| LanguageEntry {
        id,
        name: name.to_string(),
        is_active,
    };
    run(LanguageDemo {
        icons: LanguageIcons::new(&theme),
        theme,
        languages: vec![
            entry(1, "Español", true),
            entry(2, "English", false),
            entry(3, "Français", false),
            entry(4, "Deutsch", false),
        ],
        highlighted: None,
    })
}

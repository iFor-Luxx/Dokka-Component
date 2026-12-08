//! Demo del panel de idioma: elige un idioma para marcarlo como activo, con
//! el ratón o con las flechas y Enter.

mod glass;

use dokka_language_panel::{
    LanguageEntry, LanguageHit, LanguageIcons, language_hit, language_panel, language_size,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_wallpaper, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct LanguageDemo {
    theme: Theme,
    icons: LanguageIcons,
    dark: bool,
    languages: Vec<LanguageEntry>,
    highlighted: Option<LanguageHit>,
}

impl LanguageDemo {
    fn bounds(&self, size: (f32, f32)) -> dokka_scene::Rect {
        centered(language_size(&self.languages), size)
    }

    fn choose(&mut self, id: u64) {
        for entry in &mut self.languages {
            entry.is_active = entry.id == id;
        }
    }

    /// La fila siguiente o anterior a la señalada; la última es los ajustes.
    fn step(&self, forward: bool) -> LanguageHit {
        let count = self.languages.len() + 1;
        let current = match self.highlighted {
            Some(LanguageHit::Language(id)) => self.languages.iter().position(|e| e.id == id),
            Some(LanguageHit::Settings) => Some(count - 1),
            None => None,
        };
        let next = match current {
            Some(at) if forward => (at + 1) % count,
            Some(at) => (at + count - 1) % count,
            None if forward => 0,
            None => count - 1,
        };
        self.languages
            .get(next)
            .map_or(LanguageHit::Settings, |e| LanguageHit::Language(e.id))
    }
}

impl Demo for LanguageDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(self.bounds(size))
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = LanguageIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let overlay = language_panel(
            &self.theme,
            &self.icons,
            self.bounds(size),
            &self.languages,
            self.highlighted,
        );
        let height = overlay.panel.bounds.height;
        glass::paint(ctx, overlay, height)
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
                    self.choose(id);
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
            Input::Key { key } => {
                match (key.as_str(), self.highlighted) {
                    ("ArrowDown", _) => self.highlighted = Some(self.step(true)),
                    ("ArrowUp", _) => self.highlighted = Some(self.step(false)),
                    ("Enter" | " ", Some(LanguageHit::Language(id))) => self.choose(id),
                    _ => return Response::default(),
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

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
    let dark = site_is_dark();
    let theme = glass::theme(dark);
    let entry = |id: u64, name: &str, is_active: bool| LanguageEntry {
        id,
        name: name.to_string(),
        is_active,
    };
    Ok(LanguageDemo {
        icons: LanguageIcons::new(&theme),
        theme,
        dark,
        languages: vec![
            entry(1, "Español", true),
            entry(2, "English", false),
            entry(3, "Français", false),
            entry(4, "Deutsch", false),
        ],
        highlighted: None,
    })
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}

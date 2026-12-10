//! Las apps de muestra del mezclador y sus logos (`public/demos/iconos/`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dokka_scene::Bitmap;
use dokka_volume_panel::AppVolume;
use dokka_web_canvas::load_bitmap;
use wasm_bindgen::JsValue;

/// Nombre, archivo del logo y volumen con el que empieza.
const APPS: [(&str, &str, f32); 3] = [
    ("Spotify", "spotify", 0.8),
    ("Chrome", "google-chrome", 0.6),
    ("Discord", "discord", 0.35),
];

/// Los logos van llegando: el SVG se descarga y se rasteriza aparte.
pub(crate) struct Logos(Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>);

impl Logos {
    pub(crate) fn load() -> Result<Self, JsValue> {
        let loaded = Rc::new(RefCell::new(vec![None; APPS.len()]));
        for (index, (_, file, _)) in APPS.iter().enumerate() {
            let loaded = Rc::clone(&loaded);
            load_bitmap(&format!("../iconos/{file}.svg"), 96, move |bitmap| {
                if let Some(slot) = loaded.borrow_mut().get_mut(index) {
                    *slot = Some(bitmap);
                }
            })?;
        }
        Ok(Self(loaded))
    }

    /// Pone en cada app el logo que haya llegado; `true` si alguno es nuevo.
    pub(crate) fn fill(&self, apps: &mut [AppVolume]) -> bool {
        let mut changed = false;
        for (app, logo) in apps.iter_mut().zip(self.0.borrow().iter()) {
            if app.icon.is_none() && logo.is_some() {
                app.icon.clone_from(logo);
                changed = true;
            }
        }
        changed
    }
}

pub(crate) fn sample() -> Vec<AppVolume> {
    APPS.iter()
        .map(|&(name, _, level)| AppVolume {
            name: name.to_owned(),
            icon: None,
            level,
            is_muted: false,
            output: None,
        })
        .collect()
}

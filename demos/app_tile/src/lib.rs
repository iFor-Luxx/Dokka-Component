//! Demo de la baldosa de app: a la izquierda el icono tal como llega, a la derecha su baldosa.
//!
//! El sitio elige qué icono se muestra: una silueta (se centra sobre un degradado de sus
//! colores) o un cuadrado (llena toda la baldosa).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dokka_app_tile::app_tile;
use dokka_scene::{Bitmap, Icon, IconImage, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, load_bitmap, paint_backdrop, paint_icon, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Lado de cada icono en pantalla.
const SIDE: f32 = 128.0;
/// Aire entre el icono original y su baldosa.
const GAP: f32 = 120.0;

/// Logo que se muestra para cada estilo: (id del estilo, archivo en `public/demos/iconos/`).
const SAMPLES: [(&str, &str); 2] = [
    ("silueta", "google-chrome"),
    ("cuadrado", "adobe-illustrator"),
];

/// Icono original y su baldosa, cuando ya llegaron.
type Pair = Option<(Arc<Bitmap>, Arc<Bitmap>)>;

struct TileDemo {
    theme: Theme,
    pairs: Rc<RefCell<Vec<Pair>>>,
    current: usize,
}

impl TileDemo {
    fn icon(&self, bitmap: &Arc<Bitmap>, x: f32, y: f32) -> Icon {
        Icon {
            x,
            y,
            side: SIDE,
            image: Some(IconImage::Pixels(Arc::clone(bitmap))),
            placeholder: self.theme.launchpad.highlight,
            placeholder_radius: 20.0,
        }
    }

    fn label(&self, content: &str, x: f32, y: f32) -> Text {
        Text {
            x,
            center_y: y,
            content: content.to_owned(),
            size: 13.0,
            is_bold: false,
            // El texto claro del Launchpad solo se lee sobre el fondo oscuro.
            color: if backdrop_color().red < 128 {
                self.theme.launchpad.text
            } else {
                self.theme.tray.text
            },
            align: TextAlign::Center,
        }
    }
}

impl Demo for TileDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let pairs = self.pairs.borrow();
        let Some(Some((source, tile))) = pairs.get(self.current) else {
            return Ok(());
        };
        let top = (size.1 - SIDE) / 2.0;
        let left = (size.0 - (SIDE * 2.0 + GAP)) / 2.0;
        let right = left + SIDE + GAP;
        paint_icon(ctx, &self.icon(source, left, top))?;
        paint_icon(ctx, &self.icon(tile, right, top))?;
        let below = top + SIDE + 24.0;
        paint_text(ctx, &self.label("Icono original", left + SIDE / 2.0, below))?;
        paint_text(ctx, &self.label("Baldosa", right + SIDE / 2.0, below))
    }

    fn input(&mut self, _input: Input, _size: (f32, f32)) -> Response {
        Response::default()
    }

    fn set_variant(&mut self, id: &str) -> bool {
        match SAMPLES.iter().position(|(sample, _)| *sample == id) {
            Some(index) => {
                self.current = index;
                true
            }
            None => false,
        }
    }

    fn tick(&mut self, _now_ms: f64) -> bool {
        self.pairs.borrow().iter().any(Option::is_none)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let pairs: Rc<RefCell<Vec<Pair>>> = Rc::new(RefCell::new(vec![None; SAMPLES.len()]));
    for (index, (_, file)) in SAMPLES.iter().enumerate() {
        let pairs = Rc::clone(&pairs);
        load_bitmap(&format!("../iconos/{file}.svg"), 256, move |source| {
            let tile = app_tile(&source, &dokka_theme::light())
                .map_or_else(|| Arc::clone(&source), Arc::new);
            if let Some(slot) = pairs.borrow_mut().get_mut(index) {
                *slot = Some((source, tile));
            }
        })?;
    }
    run(TileDemo {
        theme: dokka_theme::light(),
        pairs,
        current: 0,
    })
}

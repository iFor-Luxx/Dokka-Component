//! Demo de la cuadrícula del Launchpad: pasa el cursor por las apps.

use dokka_app_grid::{
    AppGridItem, AppGridProps, app_at, app_highlight, app_icons, app_texts, empty_label,
};
use dokka_scene::Size;
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const NAMES: [&str; 14] = [
    "Notas",
    "Música",
    "Fotos",
    "Correo",
    "Calendario",
    "Mapas",
    "Reloj",
    "Ajustes",
    "Terminal",
    "Cámara",
    "Juegos",
    "Archivos",
    "Calculadora",
    "Tienda",
];

struct GridDemo {
    theme: Theme,
    highlighted: Option<usize>,
}

impl GridDemo {
    fn props(&self, size: (f32, f32)) -> AppGridProps {
        AppGridProps {
            apps: NAMES
                .iter()
                .map(|name| AppGridItem {
                    name: (*name).to_string(),
                    image: None,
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
    run(GridDemo {
        theme: dokka_theme::light(),
        highlighted: None,
    })
}

//! Demo del panel de búsqueda: escribe para filtrar y pasa el cursor por los resultados.

use dokka_scene::Rect;
use dokka_search_panel::{
    SearchHit, SearchPanelIcons, SearchPanelItem, SearchPanelProps, filter_search_order,
    search_panel_hit, search_panel_panel, search_panel_size,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const NAMES: [&str; 8] = [
    "Calculadora",
    "Cámara",
    "Calendario",
    "Correo",
    "Notas",
    "Música",
    "Mapas",
    "Reloj",
];
const BLINK_MS: f64 = 530.0;
const MAX_CHARACTERS: usize = 32;

struct PanelDemo {
    theme: Theme,
    icons: SearchPanelIcons,
    query: String,
    highlighted: Option<usize>,
    cursor_visible: bool,
    last_blink: f64,
}

impl PanelDemo {
    fn props(&self) -> SearchPanelProps {
        let names: Vec<String> = NAMES.iter().map(|n| (*n).to_string()).collect();
        let results = filter_search_order(&names, &self.query)
            .into_iter()
            .map(|i| SearchPanelItem::new(names[i].clone(), None))
            .collect();
        SearchPanelProps {
            query: self.query.clone(),
            results,
            highlighted: self.highlighted,
            cursor_visible: self.cursor_visible,
        }
    }

    fn bounds(props: &SearchPanelProps, size: (f32, f32)) -> Rect {
        let panel = search_panel_size(props);
        Rect {
            x: ((size.0 - panel.width) / 2.0).round(),
            y: 24.0,
            width: panel.width,
            height: panel.height,
        }
    }
}

impl Demo for PanelDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(search_panel_size(&self.props()).height + 72.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let props = self.props();
        let overlay =
            search_panel_panel(&self.theme, &self.icons, Self::bounds(&props, size), &props);
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let props = self.props();
        let bounds = Self::bounds(&props, size);
        match input {
            Input::Move { x, y } => {
                let hit = search_panel_hit(bounds, x, y, &props).map(|SearchHit::Result(i)| i);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Key { key } => {
                let mut chars = key.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None)
                        if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS =>
                    {
                        self.query.push(c);
                    }
                    _ if key == "Backspace" => {
                        self.query.pop();
                    }
                    _ => return Response::default(),
                }
                self.highlighted = None;
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            Input::Leave => Response {
                redraw: self.highlighted.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        if now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(PanelDemo {
        icons: SearchPanelIcons::new(&theme),
        theme,
        query: String::new(),
        highlighted: None,
        cursor_visible: true,
        last_blink: 0.0,
    })
}

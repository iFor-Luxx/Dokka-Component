//! Qué hay escrito, qué está abierto y cómo responde a la entrada.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dokka_liquid::{Bud, Glide};
use dokka_scene::{Bitmap, Rect};
use dokka_search_panel::{
    SearchCategory, SearchHit, SearchPanelItem, SearchPanelProps, filter_search_items,
    search_panel_hit, search_panel_size,
};
use dokka_theme::search as measures;
use dokka_web_canvas::{Input, Response};

use crate::data;

const BLINK_MS: f64 = 530.0;
const MAX_CHARACTERS: usize = 28;
/// Aire sobre la barra.
const TOP: f32 = 40.0;

pub(crate) struct SearchDemo {
    images: Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>,
    query: String,
    category: Option<SearchCategory>,
    highlighted: usize,
    hovered: Option<SearchCategory>,
    /// Se pidieron los accesos (se pulsó la barra).
    expanded: bool,
    /// Salida de los accesos redondos.
    buttons: Bud,
    /// Alto de la tarjeta mientras crece o se encoge.
    height: Glide,
    /// Lo último que se vio, para que se encoja con su contenido.
    last_results: Vec<SearchPanelItem>,
    cursor_visible: bool,
    last_blink: f64,
    last_frame: Option<f64>,
}

impl SearchDemo {
    pub(crate) fn new(images: Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>) -> Self {
        Self {
            images,
            query: String::new(),
            category: None,
            highlighted: 0,
            hovered: None,
            expanded: false,
            buttons: Bud::default(),
            height: Glide::at(measures::SEARCH_HEIGHT),
            last_results: Vec::new(),
            cursor_visible: true,
            last_blink: 0.0,
            last_frame: None,
        }
    }

    /// En marcos estrechos se encoge entero.
    pub(crate) fn scale(size: (f32, f32)) -> f32 {
        (size.0 / (measures::WIDTH + 40.0)).min(1.0)
    }

    pub(crate) fn bounds(size: (f32, f32)) -> Rect {
        Rect {
            x: ((size.0 / Self::scale(size) - measures::WIDTH) / 2.0).round(),
            y: TOP,
            width: measures::WIDTH,
            height: measures::SEARCH_HEIGHT,
        }
    }

    pub(crate) fn props(&self) -> SearchPanelProps {
        let items = data::items(&self.images.borrow());
        let results = if !self.searching() {
            self.last_results.clone()
        } else {
            filter_search_items(&items, &self.query, self.category)
        };
        SearchPanelProps {
            query: self.query.clone(),
            highlighted: (self.searching() && !results.is_empty()).then_some(self.highlighted),
            results,
            category: self.category,
            hovered: self.hovered,
            buttons: self.buttons,
            height: self.height.value(),
            cursor_visible: self.cursor_visible,
            ..SearchPanelProps::default()
        }
    }

    fn searching(&self) -> bool {
        !self.query.is_empty() || self.category.is_some()
    }

    pub(crate) fn advance(&mut self, now_ms: f64) {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        // Al buscar, los accesos se funden en la barra y esta crece; con la barra
        // vacía vuelven a salir al cabo de un momento.
        let searching = self.searching();
        self.buttons.set_open(self.expanded && !searching);
        self.buttons.tick(seconds);
        let props = self.props();
        // La tarjeta no crece hasta que los accesos casi se han recogido.
        let height = if self.buttons.taken() > 0.06 {
            measures::SEARCH_HEIGHT
        } else {
            search_panel_size(&props).height
        };
        self.height.set_target(height);
        self.height.tick(seconds);
        if searching {
            self.last_results = props.results;
        } else if self.height.value() <= measures::SEARCH_HEIGHT {
            self.last_results.clear();
        }
        if now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
    }

    fn choose(&mut self, category: SearchCategory) {
        // Pulsar la etiqueta ya elegida la quita.
        self.category = (self.category != Some(category)).then_some(category);
        self.highlighted = 0;
        self.expanded = true;
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let props = self.props();
        let scale = Self::scale(size);
        let hit =
            |x: f32, y: f32| search_panel_hit(Self::bounds(size), x / scale, y / scale, &props);
        match input {
            Input::Move { x, y } => {
                let under = hit(x, y);
                let before = (self.hovered, self.highlighted);
                self.hovered = match under {
                    Some(SearchHit::Category(category)) => Some(category),
                    _ => None,
                };
                if let Some(SearchHit::Result(index)) = under {
                    self.highlighted = index;
                }
                Response {
                    redraw: before != (self.hovered, self.highlighted),
                    pointer: under.is_some_and(|h| h != SearchHit::Field),
                }
            }
            Input::Down { x, y } => {
                match hit(x, y) {
                    Some(SearchHit::Field) => self.expanded = true,
                    Some(SearchHit::Category(category)) => self.choose(category),
                    Some(SearchHit::Result(index)) => self.highlighted = index,
                    // Fuera: vuelve a ser solo la barra.
                    None => {
                        self.query.clear();
                        self.category = None;
                        self.expanded = false;
                    }
                }
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            Input::Key { key } => self.key(&key, props.results.len().min(6)),
            Input::Leave => Response {
                redraw: self.hovered.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }

    fn key(&mut self, key: &str, rows: usize) -> Response {
        let searching = self.searching();
        let mut chars = key.chars();
        match (key, chars.next(), chars.next()) {
            ("Backspace", ..) => {
                if self.query.pop().is_none() {
                    self.category = None;
                }
                self.highlighted = 0;
            }
            ("Escape", ..) => {
                if !self.query.is_empty() {
                    self.query.clear();
                } else if self.category.take().is_none() {
                    self.expanded = false;
                }
                self.highlighted = 0;
            }
            ("ArrowDown", ..) if searching => {
                self.highlighted = (self.highlighted + 1).min(rows.saturating_sub(1));
            }
            ("ArrowUp", ..) if searching => self.highlighted = self.highlighted.saturating_sub(1),
            ("ArrowRight" | "ArrowLeft", ..) if !searching => {
                let step = if key == "ArrowRight" { 1 } else { 3 };
                let next = self
                    .hovered
                    .and_then(|current| SearchCategory::ALL.iter().position(|c| *c == current))
                    .map_or(0, |index| (index + step) % 4);
                self.hovered = SearchCategory::ALL.get(next).copied();
                self.expanded = true;
                self.buttons.open_now();
            }
            ("Enter", ..) if !searching => {
                if let Some(category) = self.hovered {
                    self.choose(category);
                }
            }
            (_, Some(c), None)
                if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS =>
            {
                self.query.push(c);
                self.highlighted = 0;
            }
            _ => return Response::default(),
        }
        self.cursor_visible = true;
        Response {
            redraw: true,
            pointer: false,
        }
    }
}

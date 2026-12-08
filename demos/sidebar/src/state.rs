//! Qué pasa al pasar, pulsar, escribir y girar la rueda.

use dokka_liquid::Glide;
use dokka_scene::Rect;
use dokka_sidebar::{
    SidebarHit, SidebarItem, SidebarParts, SidebarPlace, SidebarSection, sidebar_hit,
    sidebar_search_bounds, sidebar_step,
};
use dokka_theme::{Theme, settings as measures};
use dokka_web_canvas::{Input, Response, contains, site_is_dark};

use crate::data::{Case, sections};

const MOST: usize = 24;
/// `Glide` se detiene cerca de su meta en unidades grandes.
pub(crate) const FULL: f32 = 100.0;

pub(crate) struct SidebarDemo {
    pub case: Case,
    pub place: SidebarPlace,
    /// Flotando como en Ajustes: el contenido va al lado y no se esconde.
    pub fixed: bool,
    pub dark: bool,
    pub theme: Theme,
    pub sections: Vec<SidebarSection>,
    pub selected: usize,
    pub hovered: Option<SidebarHit>,
    pub scroll: f32,
    pub query: String,
    pub searching: bool,
    /// De 0 (a la vista) a `FULL` (escondida).
    pub hidden: Glide,
    away: bool,
    pub over_toggle: bool,
    /// La barra y la ventana tal como se pintaron.
    pub shown: Option<SidebarParts>,
    pub window: Rect,
    /// El botón de esconderla, en coordenadas de la ventana.
    pub toggle: Rect,
    last_frame: Option<f64>,
}

const NOWHERE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 0.0,
    height: 0.0,
};

/// El tema claro tal cual, o con la barra oscura y la letra blanca.
pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        let white = |alpha| dokka_scene::Color::rgba(255, 255, 255, alpha);
        theme.settings.window = dokka_scene::Color::rgba(30, 30, 34, 255);
        theme.settings.window_border = white(30);
        theme.settings.row_text = white(235);
        theme.settings.hover = white(24);
        theme.settings.sidebar = dokka_scene::Color::rgba(52, 52, 58, 200);
        theme.settings.sidebar_border = white(40);
        theme.settings.search_background = white(22);
        theme.settings.search_border = white(40);
        theme.settings.search_text = white(150);
        theme.settings.search_icon = white(150);
        theme.settings.selection = dokka_scene::Color::rgba(10, 112, 235, 255);
    }
    theme
}

impl SidebarDemo {
    pub(crate) fn new() -> Self {
        let dark = site_is_dark();
        let theme = theme(dark);
        let mut demo = Self {
            case: Case::default(),
            place: SidebarPlace::default(),
            fixed: false,
            dark,
            sections: sections(Case::default(), &theme),
            theme,
            selected: 2,
            hovered: None,
            scroll: 0.0,
            query: String::new(),
            searching: false,
            hidden: Glide::at(0.0),
            away: false,
            over_toggle: false,
            shown: None,
            window: NOWHERE,
            toggle: NOWHERE,
            last_frame: None,
        };
        demo.restart();
        demo
    }

    fn restart(&mut self) {
        self.sections = sections(self.case, &self.theme);
        self.selected = match self.case {
            Case::Files => 2,
            Case::Notes => 3,
            Case::Settings => 0,
        };
        self.hovered = None;
        self.scroll = 0.0;
        self.query.clear();
        self.searching = false;
        self.hidden = Glide::at(0.0);
        self.away = false;
    }

    /// Rehace colores e iconos si la página cambió de claro a oscuro.
    pub(crate) fn follow_theme(&mut self) {
        let dark = site_is_dark();
        if dark != self.dark {
            self.dark = dark;
            self.theme = theme(dark);
            let fresh = sections(self.case, &self.theme);
            // Lo plegado se conserva.
            for (new, old) in fresh.iter().zip(&mut self.sections) {
                for (new, old) in new.items.iter().zip(&mut old.items) {
                    old.icon.clone_from(&new.icon);
                    old.selected_icon.clone_from(&new.selected_icon);
                    for (new, old) in new.children.iter().zip(&mut old.children) {
                        old.icon.clone_from(&new.icon);
                        old.selected_icon.clone_from(&new.selected_icon);
                    }
                }
            }
        }
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        match id {
            "flotante" | "borde" | "fijo" => {
                self.place = if id == "borde" {
                    SidebarPlace::Edge
                } else {
                    SidebarPlace::Floating
                };
                self.fixed = id == "fijo";
                self.hidden = Glide::at(0.0);
                self.away = false;
            }
            _ => {
                self.case = match id {
                    "archivos" => Case::Files,
                    "notas" => Case::Notes,
                    "ajustes" => Case::Settings,
                    _ => return false,
                };
                self.restart();
            }
        }
        true
    }

    /// Las secciones, con el filtro del buscador en Ajustes.
    pub(crate) fn visible(&self) -> Vec<SidebarSection> {
        let mut sections = self.sections.clone();
        if !self.query.is_empty() {
            let query = self.query.to_lowercase();
            for section in &mut sections {
                section
                    .items
                    .retain(|item| item.label.to_lowercase().contains(&query));
            }
        }
        sections
    }

    pub(crate) fn label(&self) -> String {
        let all = self.sections.iter().flat_map(|section| &section.items);
        all.flat_map(|item| std::iter::once(item).chain(&item.children))
            .find(|item| item.id == self.selected)
            .map_or_else(String::new, |item| item.label.clone())
    }

    fn item(&mut self, id: usize) -> Option<&mut SidebarItem> {
        self.sections
            .iter_mut()
            .flat_map(|section| &mut section.items)
            .find(|item| item.id == id)
    }

    pub(crate) fn search(&self) -> Option<Rect> {
        (self.case == Case::Settings).then(|| {
            let local = Rect {
                x: 0.0,
                y: 0.0,
                ..self.window
            };
            sidebar_search_bounds(local, measures::SIDEBAR_WIDTH)
        })
    }

    fn max_scroll(&self) -> f32 {
        self.shown
            .as_ref()
            .map_or(0.0, |parts| (parts.content - parts.clip.height).max(0.0))
    }

    fn at(&self, x: f32, y: f32) -> Option<SidebarHit> {
        if self.away {
            return None;
        }
        sidebar_hit(self.shown.as_ref()?, x, y)
    }

    fn press(&mut self, hit: SidebarHit) {
        match hit {
            SidebarHit::Item(id) => self.selected = id,
            SidebarHit::Disclosure(id) => {
                if let Some(item) = self.item(id) {
                    item.open = !item.open;
                }
            }
            SidebarHit::Section(index) => {
                if let Some(section) = self.sections.get_mut(index) {
                    section.closed = !section.closed;
                }
            }
        }
    }

    fn key(&mut self, key: &str) -> bool {
        match key {
            "ArrowDown" | "ArrowUp" => {
                let rows = self.visible();
                if let Some(id) = sidebar_step(&rows, Some(self.selected), key == "ArrowDown") {
                    self.selected = id;
                }
            }
            "ArrowRight" | "ArrowLeft" => {
                if let Some(item) = self.item(self.selected) {
                    item.open = key == "ArrowRight" && !item.children.is_empty();
                }
            }
            "Backspace" if self.searching => {
                self.query.pop();
            }
            "Escape" if self.searching => self.query.clear(),
            _ if self.searching && key.chars().count() == 1 => {
                if self.query.chars().count() < MOST {
                    self.query.push_str(key);
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn handle(&mut self, input: Input, _size: (f32, f32)) -> Response {
        let (ox, oy) = (self.window.x, self.window.y);
        let redraw = match input {
            Input::Move { x, y } => {
                let (x, y) = (x - ox, y - oy);
                self.hovered = self.at(x, y);
                self.over_toggle = !self.fixed && contains(&self.toggle, x, y);
                true
            }
            Input::Down { x, y } => {
                let (x, y) = (x - ox, y - oy);
                self.searching = self
                    .search()
                    .is_some_and(|field| !self.away && contains(&field, x, y));
                if !self.fixed && contains(&self.toggle, x, y) {
                    self.away = !self.away;
                    self.hidden.set_target(if self.away { FULL } else { 0.0 });
                } else if let Some(hit) = self.at(x, y) {
                    self.press(hit);
                }
                true
            }
            Input::Wheel { delta, .. } => {
                let before = self.scroll;
                self.scroll = (self.scroll + delta).clamp(0.0, self.max_scroll());
                self.scroll != before
            }
            Input::Leave => {
                self.hovered = None;
                self.over_toggle = false;
                true
            }
            Input::Key { key } => self.key(&key),
            Input::Up { .. } => false,
        };
        Response {
            redraw,
            pointer: self.over_toggle || self.hovered.is_some(),
        }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let first = self.last_frame.is_none();
        let target = if self.away { FULL } else { 0.0 };
        let moving = self.hidden.tick(seconds * 1.8)
            || (first && (self.hidden.value() - target).abs() > 0.5);
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

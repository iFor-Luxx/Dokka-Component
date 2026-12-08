//! Demo del campo de búsqueda: pulsa para enfocar y escribe; la ✕ o Escape
//! borran. Tres estilos: Ajustes (filtra la barra lateral), Barra (sugerencias
//! que se eligen con las flechas y Enter) y Launchpad.
//!
//! Las medidas del Launchpad escalan con su pantalla, así que se calculan sobre
//! una de 2560×1440 y se centran en la demo.

mod draw;
mod sidebar;
mod theme;
mod toolbar;

use std::sync::Arc;

use dokka_icons::{search_field_icon, search_icon};
use dokka_liquid::Glide;
use dokka_scene::{Drawing, Size};
use dokka_search_field::{
    SearchFieldProps, search_bounds, search_clear_at, search_contains, search_contains_at,
    search_cursor, search_label, search_magnifier, search_panel, suggestion_at, suggestion_menu,
};
use dokka_theme::{Theme, launchpad};
use dokka_web_canvas::{
    Demo, Input, Response, paint_cursor, paint_glass, paint_icon, paint_text, paint_wallpaper, run,
    site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const SCREEN: Size = Size {
    width: 2560.0,
    height: 1440.0,
};
/// Cada cuánto parpadea el cursor, en milisegundos.
const BLINK_MS: f64 = 530.0;
const MAX_CHARACTERS: usize = 22;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Settings,
    Toolbar,
    Launchpad,
}

struct SearchDemo {
    theme: Theme,
    dark: bool,
    magnifier: Arc<Drawing>,
    toolbar_magnifier: Arc<Drawing>,
    style: Style,
    query: String,
    focused: bool,
    cursor_visible: bool,
    last_blink: f64,
    chosen: usize,
    /// El menú de sugerencias, en centésimas abierto.
    menu: Glide,
    last_frame: Option<f64>,
}

impl SearchDemo {
    fn props(&self) -> SearchFieldProps {
        SearchFieldProps {
            screen: SCREEN,
            query: self.query.clone(),
            focused: self.focused,
            cursor_visible: self.cursor_visible,
        }
    }

    fn offset(size: (f32, f32)) -> (f32, f32) {
        let middle =
            launchpad::search_top(SCREEN.height) + launchpad::search_height(SCREEN.height) / 2.0;
        (size.0 / 2.0 - SCREEN.width / 2.0, size.1 / 2.0 - middle)
    }

    /// El punto en las medidas del estilo.
    fn local(&self, size: (f32, f32), x: f32, y: f32) -> (f32, f32) {
        match self.style {
            Style::Settings => (x, y),
            Style::Toolbar => (x / toolbar::SCALE, y / toolbar::SCALE),
            Style::Launchpad => {
                let (dx, dy) = Self::offset(size);
                (x - dx, y - dy)
            }
        }
    }

    fn field(&self, size: (f32, f32)) -> dokka_scene::Rect {
        match self.style {
            Style::Settings => sidebar::field(size),
            Style::Toolbar => toolbar::field(size),
            Style::Launchpad => search_bounds(&self.props()),
        }
    }

    fn over_field(&self, size: (f32, f32), x: f32, y: f32) -> bool {
        if self.style == Style::Launchpad {
            search_contains(&self.props(), x, y)
        } else {
            search_contains_at(self.field(size), x, y)
        }
    }

    fn menu_open(&self) -> bool {
        self.style == Style::Toolbar && self.focused && !self.query.is_empty()
    }

    /// La sugerencia bajo el punto, con el menú abierto.
    fn suggestion(&self, size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        if !self.menu_open() {
            return None;
        }
        let count = toolbar::suggestions(&self.query).len();
        suggestion_at(suggestion_menu(self.field(size), count), count, x, y)
    }

    /// Deja escrita la sugerencia y cierra el menú.
    fn pick(&mut self, index: usize) {
        if let Some(idea) = toolbar::suggestions(&self.query).get(index) {
            self.query = (*idea).to_owned();
            self.focused = false;
        }
    }

    /// El menú sigue a lo escrito.
    fn sync_menu(&mut self) {
        let open = self.menu_open() && !toolbar::suggestions(&self.query).is_empty();
        self.menu.set_target(if open { 100.0 } else { 0.0 });
    }

    fn key(&mut self, key: &str) -> bool {
        let count = toolbar::suggestions(&self.query).len();
        match key {
            "Escape" => self.query.clear(),
            "Backspace" => {
                self.query.pop();
            }
            "ArrowDown" if self.menu_open() => {
                self.chosen = (self.chosen + 1).min(count.saturating_sub(1));
                return true;
            }
            "ArrowUp" if self.menu_open() => {
                self.chosen = self.chosen.saturating_sub(1);
                return true;
            }
            "Enter" if self.menu_open() => {
                self.pick(self.chosen);
                return true;
            }
            _ => {
                let mut chars = key.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None)
                        if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS =>
                    {
                        self.query.push(c);
                    }
                    _ => return false,
                }
            }
        }
        self.chosen = 0;
        true
    }

    fn draw_launchpad(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let (dx, dy) = Self::offset(size);
        ctx.translate(f64::from(dx), f64::from(dy))?;
        let props = self.props();
        paint_glass(ctx, &search_panel(&self.theme, &props))?;
        paint_icon(ctx, &search_magnifier(&self.theme, &props, &self.magnifier))?;
        paint_text(ctx, &search_label(&self.theme, &props))?;
        if self.focused {
            paint_cursor(ctx, &search_cursor(&self.theme, &props))?;
        }
        draw::clear(ctx, search_bounds(&props), &self.query)
    }

    fn paint(&self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let cursor = self.focused && self.cursor_visible;
        match self.style {
            Style::Settings => sidebar::paint(
                ctx,
                &self.theme,
                &self.toolbar_magnifier,
                &self.query,
                cursor,
                size,
            ),
            Style::Toolbar => {
                let scale = f64::from(toolbar::SCALE);
                ctx.scale(scale, scale)?;
                toolbar::Toolbar {
                    theme: &self.theme,
                    magnifier: &self.toolbar_magnifier,
                    query: &self.query,
                    focused: self.focused,
                    cursor,
                    chosen: self.chosen,
                    open: self.menu.value() / 100.0,
                }
                .paint(ctx, size)
            }
            Style::Launchpad => self.draw_launchpad(ctx, size),
        }
    }
}

impl Demo for SearchDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(380.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = theme::theme(self.dark);
            self.toolbar_magnifier = Arc::new(search_icon(self.theme.settings.search_icon));
        }
        // El Launchpad es siempre oscuro: su casilla es blanca.
        let dark = self.dark || self.style == Style::Launchpad;
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        ctx.save();
        let painted = self.paint(ctx, size);
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let response = match input {
            Input::Down { x, y } => {
                let (x, y) = self.local(size, x, y);
                if let Some(index) = self.suggestion(size, x, y) {
                    self.pick(index);
                } else if search_clear_at(self.field(size), &self.query, x, y) {
                    self.query.clear();
                    self.focused = true;
                } else {
                    self.focused = self.over_field(size, x, y);
                }
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: self.focused,
                }
            }
            Input::Move { x, y } => {
                let (x, y) = self.local(size, x, y);
                let over = self.suggestion(size, x, y);
                if let Some(index) = over {
                    self.chosen = index;
                }
                Response {
                    redraw: over.is_some(),
                    pointer: over.is_some() || self.over_field(size, x, y),
                }
            }
            Input::Key { key } if self.focused => {
                if !self.key(&key) {
                    return Response::default();
                }
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            _ => Response::default(),
        };
        self.sync_menu();
        response
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "ajustes" => Style::Settings,
            "barra" => Style::Toolbar,
            "launchpad" => Style::Launchpad,
            _ => return false,
        };
        self.focused = false;
        self.query.clear();
        self.menu = Glide::at(0.0);
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32);
        let moving = self.menu.tick(seconds);
        self.last_frame = Some(now_ms);
        if self.focused && now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
        moving || self.focused
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let dark = site_is_dark();
    let theme = theme::theme(dark);
    run(SearchDemo {
        magnifier: Arc::new(search_field_icon(theme.launchpad.search_text)),
        toolbar_magnifier: Arc::new(search_icon(theme.settings.search_icon)),
        style: Style::Settings,
        theme,
        dark,
        query: String::new(),
        focused: false,
        cursor_visible: true,
        last_blink: 0.0,
        chosen: 0,
        menu: Glide::at(0.0),
        last_frame: None,
    })
}

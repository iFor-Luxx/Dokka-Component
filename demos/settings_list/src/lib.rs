//! Demo de la barra lateral de Preferencias: pasa el cursor y escribe en el buscador, pasa
//! el cursor y pulsa una sección.

use std::sync::Arc;

use dokka_icons::{
    settings_about_icon, settings_appearance_icon, settings_dock_icon, settings_general_icon,
    settings_launchpad_icon, settings_menubar_icon, settings_shortcuts_icon, settings_taskbar_icon,
};
use dokka_scene::{Color, Drawing, Icon, Panel, Rect, Shape};
use dokka_search_field::{
    search_magnifier_at, search_panel_at, settings_search_cursor, settings_search_text,
};
use dokka_settings_list::{
    filtered_badges, filtered_empty, filtered_hover, filtered_icons, filtered_labels,
    filtered_row_at, filtered_selection, search_bounds, sidebar_panel_for,
};
use dokka_theme::{Theme, settings as measures};
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_backdrop, paint_cursor, paint_icon, paint_panel,
    paint_text, run,
};
use dokka_window_controls::{TrafficButtons, traffic_at, traffic_icons};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const NAMES: [&str; 8] = [
    "General",
    "Dock",
    "Launchpad",
    "Barra de menús",
    "Apariencia",
    "Barra de tareas",
    "Atajos",
    "Acerca de",
];
const MAX_CHARACTERS: usize = 24;

/// Alto de ventana en el que caben todas las filas con su margen debajo.
fn window_height() -> f32 {
    measures::row_top(NAMES.len()) + measures::SIDEBAR_MARGIN + measures::SIDEBAR_INSET
}

struct ListDemo {
    theme: Theme,
    glyphs: Vec<Arc<Drawing>>,
    badges: Vec<Arc<Drawing>>,
    selected: usize,
    hovered: Option<usize>,
    query: String,
    searching: bool,
    over_traffic: bool,
}

fn origin(size: (f32, f32)) -> (f32, f32) {
    (
        (size.0 - measures::sidebar_panel_width()) / 2.0 - measures::SIDEBAR_INSET,
        (size.1 - window_height()) / 2.0,
    )
}

/// Secciones cuyo nombre contiene lo escrito, como en la ventana de ajustes.
fn order(query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    NAMES
        .iter()
        .enumerate()
        .filter(|(_, name)| name.to_lowercase().contains(&query))
        .map(|(index, _)| index)
        .collect()
}

/// Las piezas de `visible`, en su orden.
fn pick(all: &[Arc<Drawing>], visible: &[usize]) -> Vec<Arc<Drawing>> {
    visible
        .iter()
        .filter_map(|index| all.get(*index).map(Arc::clone))
        .collect()
}

impl Demo for ListDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(window_height() + 48.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (x, y) = origin(size);
        ctx.translate(f64::from(x), f64::from(y))?;
        let order = order(&self.query);
        let colors = &self.theme.settings;
        let search = search_bounds();
        let sidebar = sidebar_panel_for(&self.theme, window_height());
        // El trozo de ventana opaco sobre el que flota la barra.
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: 0.0,
                    y: 0.0,
                    width: sidebar.bounds.width + measures::SIDEBAR_INSET * 2.0,
                    height: window_height(),
                },
                corner_radius: measures::CORNER_RADIUS,
                border_width: measures::SIDEBAR_BORDER_WIDTH,
                tint: colors.window,
                border: colors.window_border,
            },
        )?;
        paint_panel(ctx, &sidebar)?;
        paint_panel(
            ctx,
            &search_panel_at(
                colors.search_background,
                colors.search_border,
                search,
                measures::SEARCH_RADIUS,
                measures::SEARCH_BORDER_WIDTH,
            ),
        )?;
        paint_panel(
            ctx,
            &filtered_hover(&self.theme, self.selected, self.hovered, &order),
        )?;
        paint_panel(ctx, &filtered_selection(&self.theme, self.selected, &order))?;
        let names: Vec<String> = NAMES.iter().map(|n| (*n).to_string()).collect();
        let badges: Vec<Icon> = filtered_badges(&self.theme, &order, &pick(&self.badges, &order));
        for icon in badges
            .iter()
            .chain(filtered_icons(&self.theme, &order, &pick(&self.glyphs, &order)).iter())
        {
            paint_icon(ctx, icon)?;
        }
        for text in filtered_labels(&self.theme, self.selected, &order, &names) {
            paint_text(ctx, &text)?;
        }
        if order.is_empty() {
            paint_text(ctx, &filtered_empty(&self.theme))?;
        }
        let magnifier = search_magnifier_at(
            colors.search_icon,
            search.x + measures::SEARCH_ICON_INSET,
            search.y + (search.height - measures::SEARCH_ICON_SIDE) / 2.0,
            measures::SEARCH_ICON_SIDE,
            &Arc::new(dokka_icons::search_icon(colors.search_icon)),
        );
        paint_icon(ctx, &magnifier)?;
        paint_text(
            ctx,
            &settings_search_text(colors.search_text, search, &self.query),
        )?;
        let cursor =
            settings_search_cursor(colors.search_text, search, &self.query, self.searching);
        paint_cursor(ctx, &cursor)?;
        let traffic = TrafficButtons::new(&self.theme);
        for icon in traffic_icons(&self.theme, &traffic, true, self.over_traffic) {
            paint_icon(ctx, &icon)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (ox, oy) = origin(size);
        let order = order(&self.query);
        let search: Rect = search_bounds();
        match input {
            Input::Move { x, y } => {
                let (x, y) = (x - ox, y - oy);
                let hit = filtered_row_at(&order, x, y);
                let over_traffic = traffic_at(x, y).is_some();
                let changed = hit != self.hovered || over_traffic != self.over_traffic;
                self.hovered = hit;
                self.over_traffic = over_traffic;
                Response {
                    redraw: changed,
                    pointer: hit.is_some() || contains(&search, x, y),
                }
            }
            Input::Down { x, y } => {
                let (x, y) = (x - ox, y - oy);
                self.searching = contains(&search, x, y);
                let row = filtered_row_at(&order, x, y);
                if let Some(row) = row {
                    self.selected = row;
                }
                Response {
                    redraw: true,
                    pointer: self.searching || row.is_some(),
                }
            }
            Input::Key { key } if self.searching => Response {
                redraw: self.key(&key),
                pointer: false,
            },
            Input::Leave => {
                let traffic = std::mem::take(&mut self.over_traffic);
                Response {
                    redraw: self.hovered.take().is_some() || traffic,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

impl ListDemo {
    /// Escribe o borra en el buscador; dice si cambió algo.
    fn key(&mut self, key: &str) -> bool {
        let mut chars = key.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS => {
                self.query.push(c);
                true
            }
            _ if key == "Backspace" => self.query.pop().is_some(),
            _ => false,
        }
    }
}

/// Insignia de color de cada sección: un cuadrado redondeado sobre el lienzo de 100.
fn badge(color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::RoundedRect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
            radius: measures::BADGE_CANVAS_RADIUS,
            color,
        }],
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    let white = Color::rgba(255, 255, 255, 255);
    let glyphs = [
        settings_general_icon(white),
        settings_dock_icon(white),
        settings_launchpad_icon(white),
        settings_menubar_icon(white),
        settings_appearance_icon(white),
        settings_taskbar_icon(white),
        settings_shortcuts_icon(white),
        settings_about_icon(white),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    let badges = theme
        .settings
        .badge
        .iter()
        .map(|c| Arc::new(badge(*c)))
        .collect();
    run(ListDemo {
        theme,
        glyphs,
        badges,
        selected: 0,
        hovered: None,
        query: String::new(),
        searching: false,
        over_traffic: false,
    })
}

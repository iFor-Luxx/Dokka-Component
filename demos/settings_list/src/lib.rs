//! Demo de la barra lateral de Preferencias: pasa el cursor y pulsa una sección.

use std::sync::Arc;

use dokka_icons::{
    settings_about_icon, settings_appearance_icon, settings_dock_icon, settings_general_icon,
    settings_launchpad_icon, settings_menubar_icon, settings_shortcuts_icon, settings_taskbar_icon,
};
use dokka_scene::{Color, Drawing, Icon, Shape};
use dokka_settings_list::{
    filtered_badges, filtered_hover, filtered_icons, filtered_labels, filtered_row_at,
    filtered_selection, sidebar_panel_for,
};
use dokka_theme::{Theme, settings as measures};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_text, run,
};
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
/// Alto de la ventana de Preferencias que da el alto de la barra lateral.
const WINDOW_HEIGHT: f32 = 420.0;

struct ListDemo {
    theme: Theme,
    glyphs: Vec<Arc<Drawing>>,
    badges: Vec<Arc<Drawing>>,
    selected: usize,
    hovered: Option<usize>,
}

fn origin(size: (f32, f32)) -> (f32, f32) {
    (
        (size.0 - measures::sidebar_panel_width()) / 2.0 - measures::SIDEBAR_INSET,
        (size.1 - WINDOW_HEIGHT) / 2.0,
    )
}

fn order() -> Vec<usize> {
    (0..NAMES.len()).collect()
}

impl Demo for ListDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(WINDOW_HEIGHT + 48.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (x, y) = origin(size);
        ctx.translate(f64::from(x), f64::from(y))?;
        let order = order();
        paint_panel(ctx, &sidebar_panel_for(&self.theme, WINDOW_HEIGHT))?;
        paint_panel(
            ctx,
            &filtered_hover(&self.theme, self.selected, self.hovered, &order),
        )?;
        paint_panel(ctx, &filtered_selection(&self.theme, self.selected, &order))?;
        let names: Vec<String> = NAMES.iter().map(|n| (*n).to_string()).collect();
        let badges: Vec<Icon> = filtered_badges(&self.theme, &order, &self.badges);
        for icon in badges
            .iter()
            .chain(filtered_icons(&self.theme, &order, &self.glyphs).iter())
        {
            paint_icon(ctx, icon)?;
        }
        for text in filtered_labels(&self.theme, self.selected, &order, &names) {
            paint_text(ctx, &text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (ox, oy) = origin(size);
        let order = order();
        match input {
            Input::Move { x, y } => {
                let hit = filtered_row_at(&order, x - ox, y - oy);
                let changed = hit != self.hovered;
                self.hovered = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Down { x, y } => {
                if let Some(row) = filtered_row_at(&order, x - ox, y - oy) {
                    self.selected = row;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Leave => Response {
                redraw: self.hovered.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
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
    })
}

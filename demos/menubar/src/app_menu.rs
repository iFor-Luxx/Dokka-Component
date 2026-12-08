//! El menú de la app, bajo su nombre.

use dokka_menu_panel::{
    MenuChecks, MenuChevrons, MenuRow, menu_row_at, menu_size, submenu_overlay,
};
use dokka_scene::{Color, Rect, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_overlay, paint_shadow};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 30.0,
    offset: (0.0, 12.0),
};

pub(crate) struct AppMenu {
    theme: Theme,
    chevrons: MenuChevrons,
    checks: MenuChecks,
    rows: Vec<MenuRow>,
    highlighted: Option<usize>,
}

impl AppMenu {
    pub(crate) fn new() -> Self {
        let theme = dokka_theme::light();
        Self {
            chevrons: MenuChevrons::new(&theme),
            checks: MenuChecks::new(&theme),
            theme,
            rows: vec![
                MenuRow::item("Acerca de Archivos"),
                MenuRow::Separator,
                MenuRow::item("Ajustes…"),
                MenuRow::Separator,
                MenuRow::item("Ocultar Archivos"),
                MenuRow::item("Salir de Archivos"),
            ],
            highlighted: None,
        }
    }

    fn bounds(&self, size: (f32, f32)) -> Rect {
        centered(menu_size(&self.rows), size)
    }
}

impl Demo for AppMenu {
    fn panel(&self, size: (f32, f32)) -> Option<Rect> {
        Some(self.bounds(size))
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let overlay = submenu_overlay(
            &self.theme,
            &self.chevrons,
            &self.checks,
            self.bounds(size),
            &self.rows,
            self.highlighted,
        );
        paint_shadow(ctx, &overlay.panel, &SHADOW)?;
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = self.highlighted;
        match input {
            Input::Move { x, y } => {
                self.highlighted = menu_row_at(&self.rows, self.bounds(size), x, y);
            }
            Input::Leave => self.highlighted = None,
            _ => {}
        }
        Response {
            redraw: before != self.highlighted,
            pointer: self.highlighted.is_some(),
        }
    }
}

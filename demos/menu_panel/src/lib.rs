//! Demo del menú contextual: resaltado, marcas, separadores y un submenú.

use dokka_menu_panel::{
    MenuChecks, MenuChevrons, MenuRow, menu_overlay, menu_row_at, menu_row_top, menu_size,
    submenu_overlay,
};
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_backdrop, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const SUBMENU_ROW: usize = 3;

struct MenuDemo {
    theme: Theme,
    chevrons: MenuChevrons,
    checks: MenuChecks,
    show_in_dock: bool,
    highlighted: Option<usize>,
    sub_highlighted: Option<usize>,
}

impl MenuDemo {
    fn rows(&self) -> Vec<MenuRow> {
        vec![
            MenuRow::item("Abrir"),
            MenuRow::checked("Mostrar en el Dock", self.show_in_dock),
            MenuRow::Separator,
            MenuRow::submenu("Ordenar por"),
            MenuRow::item("Salir"),
        ]
    }

    fn sub_rows() -> Vec<MenuRow> {
        vec![
            MenuRow::item("Nombre"),
            MenuRow::item("Fecha"),
            MenuRow::item("Tamaño"),
        ]
    }

    fn bounds(&self, size: (f32, f32)) -> Rect {
        centered(menu_size(&self.rows()), size)
    }

    fn sub_bounds(&self, size: (f32, f32)) -> Rect {
        let menu = self.bounds(size);
        let sub = menu_size(&Self::sub_rows());
        Rect {
            x: menu.x + menu.width + 4.0,
            y: menu_row_top(&self.rows(), menu, SUBMENU_ROW),
            width: sub.width,
            height: sub.height,
        }
    }
}

impl Demo for MenuDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(menu_size(&self.rows()).height + 120.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let menu = self.bounds(size);
        let rows = self.rows();
        let overlay = menu_overlay(
            &self.theme,
            &self.chevrons,
            &self.checks,
            menu,
            menu.x + menu.width / 2.0,
            &rows,
            self.highlighted,
        );
        paint_overlay(ctx, &overlay)?;
        if self.highlighted == Some(SUBMENU_ROW) || self.sub_highlighted.is_some() {
            let sub = submenu_overlay(
                &self.theme,
                &self.chevrons,
                &self.checks,
                self.sub_bounds(size),
                &Self::sub_rows(),
                self.sub_highlighted,
            );
            paint_overlay(ctx, &sub)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let menu = self.bounds(size);
        let rows = self.rows();
        match input {
            Input::Move { x, y } => {
                let on_sub =
                    self.highlighted == Some(SUBMENU_ROW) || self.sub_highlighted.is_some();
                let sub_hit = on_sub
                    .then(|| menu_row_at(&Self::sub_rows(), self.sub_bounds(size), x, y))
                    .flatten();
                let main_hit = menu_row_at(&rows, menu, x, y);
                let (highlighted, sub) = match (sub_hit, main_hit) {
                    (Some(sub), _) => (Some(SUBMENU_ROW), Some(sub)),
                    (None, main) => (main, None),
                };
                let changed = highlighted != self.highlighted || sub != self.sub_highlighted;
                self.highlighted = highlighted;
                self.sub_highlighted = sub;
                Response {
                    redraw: changed,
                    pointer: highlighted.is_some(),
                }
            }
            Input::Down { x, y } => {
                if menu_row_at(&rows, menu, x, y) == Some(1) {
                    self.show_in_dock = !self.show_in_dock;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Leave => {
                let changed =
                    self.highlighted.take().is_some() | self.sub_highlighted.take().is_some();
                Response {
                    redraw: changed,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(MenuDemo {
        chevrons: MenuChevrons::new(&theme),
        checks: MenuChecks::new(&theme),
        theme,
        show_in_dock: true,
        highlighted: None,
        sub_highlighted: None,
    })
}

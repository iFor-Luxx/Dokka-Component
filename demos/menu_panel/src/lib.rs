//! Demo del menú contextual: el de la línea divisora del Dock.

mod dock_view;
mod style;

use dokka_dock::{home_line, home_line_bounds};
use dokka_menu_panel::{
    MenuChecks, MenuChevrons, MenuRow, menu_overlay, menu_overlay_side, menu_row_at, menu_row_top,
    menu_size, submenu_overlay,
};
use dokka_model::DockPosition;
use dokka_scene::{Rect, Text, TextAlign};
use dokka_theme::{Theme, menu as measures};
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_panel, paint_text, paint_wallpaper, run, site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const HIDING: usize = 0;
const MAGNIFY: usize = 1;
const POSITION: usize = 3;
const MINIMIZE: usize = 4;
const SETTINGS: usize = 6;
const POSITIONS: [(DockPosition, &str); 3] = [
    (DockPosition::Left, "Izquierda"),
    (DockPosition::Bottom, "Abajo"),
    (DockPosition::Right, "Derecha"),
];
const EFFECTS: [&str; 2] = ["Efecto genio", "Efecto escala"];
/// De la punta del menú al Dock.
const AIR: f32 = 4.0;

struct MenuDemo {
    theme: Theme,
    dark: bool,
    chevrons: MenuChevrons,
    checks: MenuChecks,
    images: dock_view::Images,
    open: bool,
    highlighted: Option<usize>,
    /// Fila cuyo submenú está abierto y su fila señalada.
    sub: Option<usize>,
    sub_highlighted: Option<usize>,
    hiding: bool,
    magnify: bool,
    position: DockPosition,
    effect: usize,
    cursor: Option<(f32, f32)>,
    /// Fotogramas que quedan por repintar mientras llegan los iconos.
    waiting: u16,
}

impl MenuDemo {
    fn rows(&self) -> Vec<MenuRow> {
        let toggle = |on: bool, what: &str| {
            let verb = if on { "Desactivar" } else { "Activar" };
            MenuRow::item(format!("{verb} {what}"))
        };
        vec![
            toggle(self.hiding, "ocultación"),
            toggle(self.magnify, "ampliación"),
            MenuRow::Separator,
            MenuRow::submenu("Posición en la pantalla"),
            MenuRow::submenu("Minimizar con"),
            MenuRow::Separator,
            MenuRow::item("Ajustes del Dock…"),
        ]
    }

    fn sub_rows(&self, row: usize) -> Vec<MenuRow> {
        if row == POSITION {
            POSITIONS
                .iter()
                .map(|(at, name)| MenuRow::checked(*name, *at == self.position))
                .collect()
        } else {
            EFFECTS
                .iter()
                .enumerate()
                .map(|(index, name)| MenuRow::checked(*name, index == self.effect))
                .collect()
        }
    }

    /// La línea divisora y la zona donde se puede pulsar.
    fn divider(&self, size: (f32, f32)) -> Option<(Rect, Rect)> {
        let items = dock_view::items(&self.theme, &self.images);
        let layout = dock_view::layout(self.position, size, &items);
        let line = layout.separator?;
        let bar = layout.bar;
        let touch = if self.position == DockPosition::Bottom {
            Rect {
                x: line.x + line.width / 2.0 - 10.0,
                width: 20.0,
                ..bar
            }
        } else {
            Rect {
                y: line.y + line.height / 2.0 - 10.0,
                height: 20.0,
                ..bar
            }
        };
        Some((bar, touch))
    }

    /// Dónde va el menú: junto a la línea, sin taparla.
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let wanted = menu_size(&self.rows());
        let Some((bar, touch)) = self.divider(size) else {
            return Rect {
                x: 0.0,
                y: 0.0,
                width: wanted.width,
                height: wanted.height,
            };
        };
        let reach = AIR + measures::POINTER_HEIGHT;
        let middle_x = touch.x + touch.width / 2.0;
        let middle_y = touch.y + touch.height / 2.0;
        let centered_y = (middle_y - wanted.height / 2.0)
            .min(size.1 - wanted.height - 8.0)
            .max(8.0);
        let (x, y) = match self.position {
            DockPosition::Bottom => (
                (middle_x - wanted.width / 2.0)
                    .min(size.0 - wanted.width - 8.0)
                    .max(8.0),
                bar.y - reach - wanted.height,
            ),
            DockPosition::Left => (bar.x + bar.width + reach, centered_y),
            DockPosition::Right => (bar.x - reach - wanted.width, centered_y),
        };
        Rect {
            x,
            y,
            width: wanted.width,
            height: wanted.height,
        }
    }

    /// El submenú, a la derecha de su fila, hacia donde apunta la flecha; a la
    /// izquierda solo si no cabe (con el Dock a la derecha).
    fn sub_bounds(&self, size: (f32, f32), row: usize) -> Rect {
        let menu = self.bounds(size);
        let mut sub = menu_size(&self.sub_rows(row));
        sub.width = 160.0;
        let right = menu.x + menu.width + measures::SUBMENU_GAP;
        let x = if right + sub.width <= size.0 - 4.0 {
            right
        } else {
            menu.x - measures::SUBMENU_GAP - sub.width
        };
        Rect {
            x,
            y: menu_row_top(&self.rows(), menu, row) - measures::PADDING,
            width: sub.width,
            height: sub.height,
        }
    }

    fn set_open(&mut self, open: bool) {
        self.open = open;
        self.highlighted = None;
        self.sub = None;
        self.sub_highlighted = None;
    }

    fn choose(&mut self) {
        if let (Some(row), Some(index)) = (self.sub, self.sub_highlighted) {
            if row == POSITION {
                if let Some((at, _)) = POSITIONS.get(index) {
                    self.position = *at;
                }
            } else {
                self.effect = index;
            }
            self.set_open(false);
            return;
        }
        match self.highlighted {
            Some(HIDING) => self.hiding = !self.hiding,
            Some(MAGNIFY) => self.magnify = !self.magnify,
            Some(row @ (POSITION | MINIMIZE)) => {
                self.sub = Some(row);
                self.sub_highlighted = Some(0);
                return;
            }
            Some(SETTINGS) => {}
            _ => return,
        }
        self.set_open(false);
    }

    /// Mueve el resaltado con el teclado, saltando las líneas.
    fn step(&mut self, by: isize) {
        let (rows, current) = match self.sub {
            Some(row) if self.sub_highlighted.is_some() => {
                (self.sub_rows(row), self.sub_highlighted)
            }
            _ => (self.rows(), self.highlighted),
        };
        let items: Vec<usize> = (0..rows.len())
            .filter(|i| matches!(rows.get(*i), Some(MenuRow::Item(_))))
            .collect();
        let count = items.len() as isize;
        let at = current.and_then(|c| items.iter().position(|i| *i == c));
        let next = match at {
            Some(at) => at as isize + by,
            None if by < 0 => count - 1,
            None => 0,
        };
        let next = items.get(next.rem_euclid(count.max(1)) as usize).copied();
        if self.sub_highlighted.is_some() {
            self.sub_highlighted = next;
        } else {
            self.highlighted = next;
            self.sub = next.filter(|row| matches!(*row, POSITION | MINIMIZE));
        }
    }

    fn pointed(&mut self, x: f32, y: f32, size: (f32, f32)) {
        if let Some(row) = self.sub {
            let bounds = self.sub_bounds(size, row);
            if contains(&bounds, x, y) {
                self.highlighted = Some(row);
                self.sub_highlighted = menu_row_at(&self.sub_rows(row), bounds, x, y);
                return;
            }
        }
        self.sub_highlighted = None;
        match menu_row_at(&self.rows(), self.bounds(size), x, y) {
            Some(row) => {
                self.highlighted = Some(row);
                self.sub = matches!(row, POSITION | MINIMIZE).then_some(row);
            }
            // Fuera de las filas el submenú abierto se queda.
            None => self.highlighted = self.sub,
        }
    }
}

impl Demo for MenuDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(420.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = style::theme(self.dark);
            self.chevrons = MenuChevrons::new(&self.theme);
            self.checks = MenuChecks::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let items = dock_view::items(&self.theme, &self.images);
        let near = self.cursor.filter(|(x, y)| {
            self.divider(size).is_some_and(|(bar, _)| {
                let wide = Rect {
                    x: bar.x - 20.0,
                    y: bar.y - 20.0,
                    width: bar.width + 40.0,
                    height: bar.height + 40.0,
                };
                contains(&wide, *x, *y)
            })
        });
        if self.hiding && !self.open && near.is_none() {
            let screen = dock_view::screen(self.position, size);
            let bounds = home_line_bounds(screen, self.position);
            paint_panel(ctx, &home_line(&self.theme, bounds))?;
        } else {
            let magnified = near.filter(|_| self.magnify && !self.open);
            let props = dock_view::props(&items, self.position, magnified);
            dock_view::paint(ctx, &self.theme, &props, size)?;
        }
        if !self.open {
            return paint_text(
                ctx,
                &Text {
                    x: size.0 / 2.0,
                    center_y: size.1 / 2.0,
                    content: "Haz clic derecho en la línea del Dock.".to_owned(),
                    size: 13.0,
                    is_bold: false,
                    color: self.theme.menu.text,
                    align: TextAlign::Center,
                },
            );
        }
        let rows = self.rows();
        let bounds = self.bounds(size);
        let Some((_, touch)) = self.divider(size) else {
            return Ok(());
        };
        let overlay = match self.position {
            DockPosition::Bottom => menu_overlay(
                &self.theme,
                &self.chevrons,
                &self.checks,
                bounds,
                touch.x + touch.width / 2.0,
                &rows,
                self.highlighted,
            ),
            side => menu_overlay_side(
                &self.theme,
                &self.chevrons,
                &self.checks,
                bounds,
                (touch.y + touch.height / 2.0, side == DockPosition::Left),
                &rows,
                self.highlighted,
            ),
        };
        style::paint(ctx, overlay)?;
        if let Some(row) = self.sub {
            let overlay = submenu_overlay(
                &self.theme,
                &self.chevrons,
                &self.checks,
                self.sub_bounds(size, row),
                &self.sub_rows(row),
                self.sub_highlighted,
            );
            style::paint(ctx, overlay)?;
        }
        Ok(())
    }

    fn tick(&mut self, _now_ms: f64) -> bool {
        let missing = self.images.borrow().iter().any(Option::is_none);
        self.waiting = if missing {
            self.waiting.saturating_sub(1)
        } else {
            self.waiting.min(1).saturating_sub(1)
        };
        self.waiting > 0
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let redraw = |pointer| Response {
            redraw: true,
            pointer,
        };
        match input {
            Input::Move { x, y } => {
                self.cursor = Some((x, y));
                if self.open {
                    self.pointed(x, y, size);
                }
                let on_divider = self
                    .divider(size)
                    .is_some_and(|(_, touch)| contains(&touch, x, y));
                redraw(on_divider || (self.open && self.highlighted.is_some()))
            }
            Input::Down { x, y } => {
                if self
                    .divider(size)
                    .is_some_and(|(_, touch)| contains(&touch, x, y))
                {
                    self.set_open(!self.open);
                    return redraw(true);
                }
                if !self.open {
                    return Response::default();
                }
                self.pointed(x, y, size);
                let on_sub = self
                    .sub
                    .is_some_and(|row| contains(&self.sub_bounds(size, row), x, y));
                if on_sub || contains(&self.bounds(size), x, y) {
                    self.choose();
                } else {
                    self.set_open(false);
                }
                redraw(false)
            }
            Input::Leave => {
                self.cursor = None;
                redraw(false)
            }
            Input::Key { key } => {
                match key.as_str() {
                    "Enter" | " " if !self.open => self.set_open(true),
                    _ if !self.open => return Response::default(),
                    "ArrowDown" => self.step(1),
                    "ArrowUp" => self.step(-1),
                    "ArrowRight" if self.sub.is_some() => self.sub_highlighted = Some(0),
                    "ArrowLeft" => self.sub_highlighted = None,
                    "Escape" => self.set_open(false),
                    "Enter" | " " => self.choose(),
                    _ => return Response::default(),
                }
                redraw(false)
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let dark = site_is_dark();
    let theme = style::theme(dark);
    run(MenuDemo {
        chevrons: MenuChevrons::new(&theme),
        checks: MenuChecks::new(&theme),
        theme,
        dark,
        images: dock_view::load_images()?,
        open: true,
        highlighted: None,
        sub: None,
        sub_highlighted: None,
        hiding: false,
        magnify: false,
        position: DockPosition::Bottom,
        effect: 0,
        cursor: None,
        waiting: 600,
    })
}

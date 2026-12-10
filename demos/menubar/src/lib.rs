//! Demo de la barra superior: pulsa un icono, o quédate sobre él, y se abre
//! su panel; con uno abierto, pasa a otro. Se cierra al pulsar fuera o con
//! Escape, y solo si lo abrió el cursor, también al irse.

mod app_menu;
mod layer;
mod panels;
mod stage;

use std::sync::Arc;

use dokka_battery_panel::BatteryPanelIcons;
use dokka_icons::{TrayIcons, menubar_icon, update_tray_icon};
use dokka_menubar::{
    MenubarBackdrop, MenubarEntry, MenubarHit, MenubarMotion, MenubarOpen, MenubarProps,
    MenubarStyle, menubar, menubar_anchor, menubar_backdrop, menubar_cell, menubar_hit,
};
use dokka_scene::{IconImage, Rect, Size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_frost, paint_gradual_blur, paint_scene, paint_wallpaper,
    run, site_is_dark,
};
use panels::{Panels, SEARCH};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Cuánto baja Spotlight para quedar hacia el centro de la pantalla.
const SEARCH_DROP: f32 = 80.0;

struct MenubarDemo {
    theme: Theme,
    entries: Vec<MenubarEntry>,
    mark: IconImage,
    update: IconImage,
    /// Lo que está bajo el cursor.
    hovered: Option<MenubarHit>,
    open: MenubarOpen,
    panels: Panels,
    /// El panel tiene el botón pulsado: sigue recibiendo el arrastre.
    held: bool,
    style: MenubarStyle,
    motion: MenubarMotion,
    last_frame: Option<f64>,
    /// El fondo con su difuminado, ya pintado, y con qué se pintó.
    backdrop: layer::Layer,
    painted_with: Option<(bool, MenubarStyle)>,
    /// Fotos de los paneles que se están animando, y si hay que repetirlas.
    shots: Vec<stage::Shot>,
    stale: bool,
    /// El último panel contado al movimiento, para saber cuándo cambia.
    told: Option<MenubarHit>,
}

impl MenubarDemo {
    fn props(&self, width: f32) -> MenubarProps<'_> {
        // En marcos estrechos se quitan elementos por la izquierda de la fila.
        let skip = if width < 460.0 { 3 } else { 0 };
        MenubarProps {
            mark: Some(self.mark.clone()),
            app_name: "Archivos",
            entries: self.entries.get(skip..).unwrap_or_default(),
            update: Some(self.update.clone()),
            clock: "10:09",
            active: self.open.current().or(self.hovered),
        }
    }

    /// Cuánto hay que mover el panel abierto para que cuelgue de su icono, y
    /// la zona que ocupa ya movido.
    fn place(&self, hit: MenubarHit, size: (f32, f32)) -> Option<((f32, f32), Rect)> {
        let own = self.panels.get(hit)?.panel(size)?;
        // Spotlight no cuelga de la lupa: sale en medio de la pantalla.
        if hit == SEARCH {
            let lower = Rect {
                y: own.y + SEARCH_DROP,
                ..own
            };
            return Some(((0.0, SEARCH_DROP), lower));
        }
        let wanted = Size {
            width: own.width,
            height: own.height,
        };
        let there = menubar_anchor(size.0, &self.props(size.0), hit, wanted);
        Some(((there.x - own.x, there.y - own.y), there))
    }

    /// El centro del icono de `hit`, de donde brota su panel.
    fn icon_center(&self, hit: MenubarHit, width: f32) -> Option<f32> {
        let cell = menubar_cell(width, &self.props(width), hit)?;
        Some(match hit {
            // El hueco del menú es toda la barra: el logo está a la izquierda.
            MenubarHit::Menu => cell.x + 8.0,
            _ => cell.x + cell.width / 2.0,
        })
    }

    /// Spotlight y el Centro de control no son una tarjeta: brotan aparte.
    fn is_card(&self, hit: MenubarHit) -> bool {
        hit != SEARCH && hit != MenubarHit::Entry(6)
    }

    /// Cuenta al movimiento qué hay abierto ahora y dónde.
    fn follow(&mut self, size: (f32, f32)) {
        let open = self
            .open
            .current()
            .and_then(|hit| self.place(hit, size).map(|(_, there)| (hit, there)));
        let morph = open.is_some_and(|(hit, _)| {
            self.is_card(hit) && self.motion.panel().is_some_and(|old| self.is_card(old))
        });
        self.motion.follow(open, morph);
        // Al abrir, cambiar o cerrar, las fotos viejas no valen.
        let hit = open.map(|(hit, _)| hit);
        if hit != self.told {
            if let Some(old) = self.told.and_then(|old| self.panels.get_mut(old)) {
                old.dismiss();
            }
            self.told = hit;
            self.stale = true;
        }
    }

    /// Pasa una entrada al panel abierto, en sus propias coordenadas.
    fn forward(&mut self, input: Input, size: (f32, f32)) -> Response {
        let Some(hit) = self.open.current() else {
            return Response::default();
        };
        let Some(((dx, dy), _)) = self.place(hit, size) else {
            return Response::default();
        };
        let input = match input {
            Input::Move { x, y } => Input::Move {
                x: x - dx,
                y: y - dy,
            },
            Input::Down { x, y } => Input::Down {
                x: x - dx,
                y: y - dy,
            },
            Input::Up { x, y } => Input::Up {
                x: x - dx,
                y: y - dy,
            },
            other => other,
        };
        self.panels
            .get_mut(hit)
            .map_or_else(Response::default, |panel| {
                panel.placed((dx, dy));
                panel.input(input, size)
            })
    }
}

impl Demo for MenubarDemo {
    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "difuminado" => MenubarStyle::Fade,
            "bloque" => MenubarStyle::Block,
            _ => return false,
        };
        true
    }

    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(600.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let look = (site_is_dark(), self.style);
        if !self.backdrop.fits(size) || self.painted_with != Some(look) {
            self.backdrop.resize(size)?;
            paint_wallpaper(&self.backdrop.ctx, size.0, size.1, look.0)?;
            match menubar_backdrop(size.0, self.style) {
                MenubarBackdrop::Fade(veil) => paint_gradual_blur(&self.backdrop.ctx, &veil)?,
                MenubarBackdrop::Block { panel, radius } => {
                    paint_frost(&self.backdrop.ctx, &panel, radius)?
                }
            }
            self.painted_with = Some(look);
            self.stale = true;
        }
        self.backdrop.blit(ctx)?;
        paint_scene(ctx, &menubar(&self.theme, size.0, &self.props(size.0)))?;
        // Puede haberse abierto o cerrado tras una espera, o cambiado de tamaño.
        self.follow(size);
        self.paint_panel_motion(ctx, size)
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self.last_frame.map_or(1.0 / 60.0, |last| {
            ((now_ms - last) / 1000.0).clamp(0.0, 0.05) as f32
        });
        let waiting = self.open.tick(seconds);
        let moving = self.motion.tick(seconds);
        // Parado, el reloj se olvida: la siguiente animación empieza de cero.
        self.last_frame = (moving || waiting).then_some(now_ms);
        let panel = self
            .open
            .current()
            .and_then(|hit| self.panels.get_mut(hit))
            .is_some_and(|panel| panel.tick(now_ms));
        waiting || moving || panel
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = self.open;
        let response = self.handle(input, size);
        if self.open != before {
            self.follow(size);
            return Response {
                redraw: true,
                ..response
            };
        }
        response
    }
}

impl MenubarDemo {
    fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let redraw = Response {
            redraw: true,
            pointer: true,
        };
        let on_bar = |demo: &Self, x, y| menubar_hit(size.0, &demo.props(size.0), x, y);
        let over_panel = |demo: &Self, x, y| {
            demo.open
                .current()
                .and_then(|hit| Some((hit, demo.place(hit, size)?)))
                .is_some_and(|(hit, ((dx, dy), area))| {
                    contains(&area, x, y)
                        || demo
                            .panels
                            .get(hit)
                            .is_some_and(|panel| panel.covers(x - dx, y - dy, size))
                })
        };
        match input {
            Input::Down { x, y } => {
                if let Some(hit) = on_bar(self, x, y) {
                    self.open.press(hit);
                    redraw
                } else if over_panel(self, x, y) {
                    self.held = true;
                    self.open.hold();
                    self.forward(input, size)
                } else {
                    self.open.close();
                    redraw
                }
            }
            Input::Move { x, y } => {
                if self.held {
                    return self.forward(input, size);
                }
                let before = (self.hovered, self.open);
                self.hovered = on_bar(self, x, y);
                if let Some(hit) = self.hovered {
                    // Spotlight es para escribir: solo se abre pulsando.
                    if hit == SEARCH && !self.open.is_pinned() {
                        self.open.away();
                    } else {
                        self.open.hover(hit);
                    }
                    return Response {
                        redraw: before != (self.hovered, self.open),
                        pointer: true,
                    };
                }
                if over_panel(self, x, y) {
                    self.open.inside();
                } else {
                    self.open.away();
                }
                let inner = self.forward(input, size);
                Response {
                    redraw: inner.redraw || before != (self.hovered, self.open),
                    pointer: inner.pointer && over_panel(self, x, y),
                }
            }
            Input::Up { .. } => {
                self.held = false;
                let inner = self.forward(input, size);
                Response {
                    redraw: inner.redraw,
                    pointer: inner.pointer,
                }
            }
            Input::Leave => {
                self.held = false;
                let before = self.open;
                let had = self.hovered.take().is_some();
                self.open.away();
                let inner = self.forward(input, size);
                Response {
                    redraw: had || inner.redraw || before != self.open,
                    pointer: false,
                }
            }
            Input::Key { ref key } if key == "Escape" => {
                self.open.close();
                redraw
            }
            _ => self.forward(input, size),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    let tray = TrayIcons::new(&theme);
    let icon = |drawing| MenubarEntry::Icon(Some(IconImage::Drawing(drawing)));
    let entries = vec![
        MenubarEntry::Battery {
            image: Some(IconImage::Drawing(
                BatteryPanelIcons::new(&theme).menubar(82, false),
            )),
            percent: Some(82),
        },
        icon(Arc::clone(&tray.volume)),
        icon(Arc::clone(&tray.network)),
        icon(Arc::clone(&tray.music)),
        MenubarEntry::Language("ES".to_owned()),
        icon(Arc::clone(&tray.search)),
        icon(Arc::clone(&tray.control)),
    ];
    run(MenubarDemo {
        mark: IconImage::Drawing(Arc::new(menubar_icon(theme.menubar.text))),
        update: IconImage::Drawing(Arc::new(update_tray_icon(theme.menubar.text))),
        theme,
        entries,
        hovered: None,
        open: MenubarOpen::default(),
        panels: Panels::new()?,
        held: false,
        style: MenubarStyle::default(),
        motion: MenubarMotion::default(),
        last_frame: None,
        backdrop: layer::Layer::new()?,
        painted_with: None,
        shots: Vec::new(),
        stale: true,
        told: None,
    })
}

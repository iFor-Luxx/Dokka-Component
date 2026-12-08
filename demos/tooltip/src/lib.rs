//! Demo de las tres ayudas flotantes. Ayuda: deja el ratón quieto sobre un
//! botón. Consejo: sale solo al momento; se cierra con su
//! ✕ o al usar la estrella, y no vuelve hasta elegir de nuevo el estilo. Dock:
//! pasa por los iconos. Con el teclado, las flechas recorren los botones y
//! Escape cierra.

mod dock;
mod draw;
mod help;
mod theme;
mod tip;

use dokka_liquid::Bounce;
use dokka_theme::Theme;
use dokka_tooltip::{HelpDelay, TIP_DELAY, tip_close};
use dokka_web_canvas::{Demo, Input, Response, contains, paint_backdrop, run, site_is_dark};
use theme::Style;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct TooltipDemo {
    style: Style,
    theme: Theme,
    dark: bool,
    delay: HelpDelay,
    /// Dónde estaba el cursor al salir la ayuda.
    pointer_x: f32,
    hovered: Option<usize>,
    open: bool,
    /// Segundos que faltan para que el consejo se ofrezca.
    waiting: Option<f32>,
    favorite: bool,
    grow: Bounce,
    last_frame: Option<f64>,
}

impl TooltipDemo {
    fn set_open(&mut self, open: bool) {
        self.open = open;
        self.waiting = None;
        self.grow.set_target(if open { 1.0 } else { 0.0 });
    }

    fn step(&mut self, key: &str) -> bool {
        let count = match self.style {
            Style::Help => 3,
            Style::Dock => 4,
            Style::Tip => {
                match key {
                    "Escape" => self.set_open(false),
                    "Enter" | " " => self.set_open(!self.open),
                    _ => return false,
                }
                return true;
            }
        };
        let next = match (key, self.hovered) {
            ("ArrowRight", at) => Some(at.map_or(0, |i| (i + 1) % count)),
            ("ArrowLeft", at) => Some(at.map_or(count - 1, |i| (i + count - 1) % count)),
            ("Escape", _) => None,
            _ => return false,
        };
        self.hovered = next;
        self.delay.hover(next);
        true
    }
}

impl Demo for TooltipDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = theme::theme(self.style, self.dark);
        }
        ctx.save();
        let painted = match self.style {
            Style::Help => {
                paint_backdrop(ctx, size.0, size.1);
                help::paint(
                    ctx,
                    &self.theme,
                    size,
                    self.dark,
                    self.delay.shown().map(|at| (at, self.delay.opacity())),
                    self.pointer_x,
                )
            }
            Style::Tip => tip::paint(
                ctx,
                &self.theme,
                size,
                self.dark,
                self.favorite,
                self.grow.value(),
            ),
            Style::Dock => dock::paint(ctx, &self.theme, size, self.dark, self.hovered),
        };
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let redraw = |pointer| Response {
            redraw: true,
            pointer,
        };
        match input {
            Input::Move { x, y } => match self.style {
                Style::Help => {
                    let over = help::hit(size, x, y);
                    // Mientras se espera, la ayuda sigue al cursor.
                    if self.delay.shown() != over || over.is_none() {
                        self.pointer_x = x;
                    }
                    self.delay.hover(over);
                    self.hovered = over;
                    redraw(over.is_some())
                }
                Style::Dock => {
                    self.hovered = dock::hit(size, x, y);
                    redraw(false)
                }
                Style::Tip => {
                    let close = self.open && contains(&tip_close(tip::place(size).bounds), x, y);
                    redraw(close || contains(&tip::star(size), x, y))
                }
            },
            Input::Down { x, y } if self.style == Style::Tip => {
                if self.open && contains(&tip_close(tip::place(size).bounds), x, y) {
                    self.set_open(false);
                } else if contains(&tip::star(size), x, y) {
                    // Quien ya usa la función no necesita el consejo.
                    self.favorite = !self.favorite;
                    self.set_open(false);
                }
                redraw(true)
            }
            Input::Leave if self.style != Style::Tip => {
                self.hovered = None;
                self.delay.hover(None);
                redraw(false)
            }
            Input::Key { key } => {
                if self.step(&key) {
                    redraw(false)
                } else {
                    Response::default()
                }
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32);
        let waiting = self.delay.tick(seconds);
        let growing = self.grow.tick(seconds);
        if let Some(left) = self.waiting {
            let left = left - seconds.min(0.1);
            if left > 0.0 {
                self.waiting = Some(left);
            } else {
                self.set_open(true);
            }
        }
        let moving =
            waiting || growing || self.waiting.is_some() || self.open && self.grow.value() < 0.01;
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "ayuda" => Style::Help,
            "consejo" => Style::Tip,
            "dock" => Style::Dock,
            _ => return false,
        };
        self.theme = theme::theme(self.style, self.dark);
        self.delay = HelpDelay::default();
        self.hovered = None;
        self.open = false;
        self.grow = Bounce::at(0.0);
        self.favorite = false;
        self.waiting = (self.style == Style::Tip).then_some(TIP_DELAY);
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let dark = site_is_dark();
    run(TooltipDemo {
        style: Style::Help,
        theme: theme::theme(Style::Help, dark),
        dark,
        delay: HelpDelay::default(),
        pointer_x: 0.0,
        hovered: None,
        open: false,
        waiting: None,
        favorite: false,
        grow: Bounce::at(0.0),
        last_frame: None,
    })
}

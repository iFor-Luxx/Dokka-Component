//! Demo del menú de opciones: pulsa la casilla y elige; también arrastrando y
//! soltando, o con las flechas, Intro y Escape.

mod paint;

use dokka_dropdown_list::{DROPDOWN_LIST_HEIGHT, dropdown_list_hit, dropdown_list_menu_bounds};
use dokka_liquid::Unfold;
use dokka_scene::Rect;
use dokka_web_canvas::{Demo, Input, Response, contains, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const ZONES: [&str; 8] = [
    "(UTC−08:00) Los Ángeles",
    "(UTC−06:00) Ciudad de México",
    "(UTC−05:00) Bogotá, Lima",
    "(UTC−04:00) Santiago",
    "(UTC−03:00) Buenos Aires",
    "(UTC+00:00) Londres",
    "(UTC+01:00) Madrid",
    "(UTC+09:00) Tokio",
];
const WIDTH: f32 = 270.0;
const DEMO_HEIGHT: f32 = 520.0;
/// Lo que hay que arrastrar desde la casilla para elegir al soltar.
const DRAG: f32 = 8.0;

#[derive(Default)]
struct ListDemo {
    selected: usize,
    highlighted: Option<usize>,
    unfold: Unfold,
    hovered: bool,
    /// Dónde se pulsó la casilla, mientras no se suelte.
    held_from: Option<(f32, f32)>,
    last_frame: Option<f64>,
}

fn button(size: (f32, f32)) -> Rect {
    Rect {
        x: (size.0 - WIDTH) / 2.0,
        y: (size.1 - DROPDOWN_LIST_HEIGHT) / 2.0,
        width: WIDTH,
        height: DROPDOWN_LIST_HEIGHT,
    }
}

const REDRAW: Response = Response {
    redraw: true,
    pointer: false,
};

impl ListDemo {
    fn menu(&self, size: (f32, f32)) -> Rect {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: size.0,
            height: size.1,
        };
        dropdown_list_menu_bounds(button(size), ZONES.len(), self.selected, screen)
    }

    fn open(&mut self) {
        self.unfold.set(true);
        self.highlighted = Some(self.selected);
    }

    fn close(&mut self) {
        self.unfold.set(false);
        self.highlighted = None;
    }

    fn choose(&mut self, index: usize) {
        // Se cierra desde donde está: el menú no salta a la opción nueva.
        self.unfold.set(false);
        self.selected = index;
        self.highlighted = None;
    }

    fn key(&mut self, key: &str) -> Response {
        if !self.unfold.is_open() {
            if !matches!(key, "Enter" | " " | "ArrowDown" | "ArrowUp") {
                return Response::default();
            }
            self.open();
            return REDRAW;
        }
        let current = self.highlighted.unwrap_or(self.selected);
        match key {
            "ArrowDown" => self.highlighted = Some((current + 1).min(ZONES.len() - 1)),
            "ArrowUp" => self.highlighted = Some(current.saturating_sub(1)),
            "Enter" | " " => self.choose(current),
            "Escape" => self.close(),
            _ => return Response::default(),
        }
        REDRAW
    }
}

impl Demo for ListDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(DEMO_HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint::paint(ctx, size, button(size), self.menu(size), self)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let menu = self.menu(size);
        let open = self.unfold.is_open();
        let over = |x, y| dropdown_list_hit(menu, ZONES.len(), x, y);
        match input {
            Input::Move { x, y } => {
                self.hovered = !open && contains(&button(size), x, y);
                if open {
                    self.highlighted = over(x, y);
                }
                Response {
                    redraw: true,
                    pointer: self.hovered || (open && self.highlighted.is_some()),
                }
            }
            Input::Down { x, y } => {
                if !open {
                    if contains(&button(size), x, y) {
                        self.held_from = Some((x, y));
                        self.open();
                    }
                } else if let Some(index) = over(x, y) {
                    self.choose(index);
                } else if !contains(&menu, x, y) {
                    self.close();
                }
                REDRAW
            }
            Input::Up { x, y } => {
                let dragged = self
                    .held_from
                    .take()
                    .is_some_and(|(from_x, from_y)| (x - from_x).hypot(y - from_y) > DRAG);
                if dragged && let Some(index) = over(x, y) {
                    self.choose(index);
                }
                REDRAW
            }
            Input::Leave => {
                (self.hovered, self.held_from) = (false, None);
                REDRAW
            }
            Input::Key { key } => self.key(&key),
            Input::Wheel { .. } => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        self.unfold.tick(seconds)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ListDemo {
        selected: 2,
        ..ListDemo::default()
    })
}

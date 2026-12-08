//! Demo de las tres etiquetas. Aviso: las variantes. Ficha: pulsa una para
//! seleccionarla, bórrala con Suprimir o escribe otra. Contador: sube con cada
//! mensaje, dando un saltito, y desaparece al leerlos.

mod counter;
mod draw;
mod notices;
mod tokens;

use dokka_liquid::Bounce;
use dokka_tag::TokenList;
use dokka_web_canvas::{Demo, Input, Response, contains, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Notice,
    Token,
    Counter,
}

struct TagDemo {
    style: Style,
    list: TokenList,
    /// Dónde quedaron las fichas al pintar, sin ampliar.
    places: Vec<dokka_scene::Rect>,
    count: u32,
    pop: Bounce,
    hovered: Option<usize>,
    last_frame: Option<f64>,
}

impl TagDemo {
    fn arrive(&mut self) {
        self.count += 1;
        self.pop.nudge(0.35);
    }
}

impl Demo for TagDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(320.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let dark = site_is_dark();
        ctx.save();
        let painted = match self.style {
            Style::Notice => notices::paint(ctx, size, dark),
            Style::Token => {
                self.places = tokens::layout(ctx, &self.list, size).0;
                tokens::paint(ctx, &self.list, size, dark)
            }
            Style::Counter => {
                counter::paint(ctx, self.count, self.pop.value(), self.hovered, size, dark)
            }
        };
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let redraw = |pointer| Response {
            redraw: true,
            pointer,
        };
        match (self.style, input) {
            (Style::Token, Input::Down { x, y }) => {
                let (x, y) = (x / tokens::SCALE, y / tokens::SCALE);
                self.list.selected = self.places.iter().position(|at| contains(at, x, y));
                redraw(false)
            }
            (Style::Token, Input::Move { x, y }) => {
                let (x, y) = (x / tokens::SCALE, y / tokens::SCALE);
                Response {
                    redraw: false,
                    pointer: self.places.iter().any(|at| contains(at, x, y)),
                }
            }
            (Style::Token, Input::Key { key }) => {
                if self.list.key(&key) {
                    redraw(false)
                } else {
                    Response::default()
                }
            }
            (Style::Counter, Input::Move { x, y }) => {
                self.hovered = counter::hit(size, x, y);
                redraw(self.hovered.is_some())
            }
            (Style::Counter, Input::Down { x, y }) => {
                match counter::hit(size, x, y) {
                    Some(0) => self.arrive(),
                    Some(_) => self.count = 0,
                    None => return Response::default(),
                }
                redraw(true)
            }
            (Style::Counter, Input::Key { key }) => {
                match key.as_str() {
                    "Enter" | " " | "ArrowUp" => self.arrive(),
                    "Escape" => self.count = 0,
                    _ => return Response::default(),
                }
                redraw(false)
            }
            (_, Input::Leave) => {
                self.hovered = None;
                redraw(false)
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32);
        let moving = self.pop.tick(seconds);
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "aviso" => Style::Notice,
            "ficha" => Style::Token,
            "contador" => Style::Counter,
            _ => return false,
        };
        self.hovered = None;
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(TagDemo {
        style: Style::Notice,
        list: TokenList {
            items: vec!["Juan Chávez".to_owned(), "Ana Torres".to_owned()],
            ..TokenList::default()
        },
        places: Vec::new(),
        count: 3,
        pop: Bounce::at(0.0),
        hovered: None,
        last_frame: None,
    })
}

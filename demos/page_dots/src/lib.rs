//! Demo de los puntos de página, con más páginas de las que caben, en dos
//! estilos: Cristal (se puede arrastrar por la cápsula) y Líquido (el punto
//! activo viaja hecho gota). También con las flechas.
//!
//! Los puntos escalan con el ancho de la pantalla del Launchpad, así que se
//! calculan sobre la de referencia, con puntos de 16, y se centran.

mod glass;

use dokka_liquid::Glide;
use dokka_page_dots::{
    DotFlow, PageDotsProps, control_capsule, control_dots, control_page, drop_outlines,
    window_first,
};
use dokka_scene::{Color, Panel, Size};
use dokka_theme::{Theme, launchpad};
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_dot, paint_fluid, paint_wallpaper, run, site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAGES: usize = 14;
/// Se empieza a mitad de la fila, con las dos puntas encogidas.
const START: usize = 7;
const START_FIRST: usize = 2;
const SCREEN: Size = Size {
    width: 5120.0,
    height: 2880.0,
};

/// El claro con los puntos oscuros, o el oscuro con los puntos blancos.
fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let (red, soft) = if dark { (255, 90) } else { (0, 77) };
    theme.launchpad.dot_active = Color::rgba(red, red, red, 255);
    theme.launchpad.dot_inactive = Color::rgba(red, red, red, soft);
    theme
}

struct DotsDemo {
    theme: Theme,
    dark: bool,
    liquid: bool,
    current: usize,
    flow: DotFlow,
    /// Primera página visible, y su recorrido animado (en centésimas).
    first: usize,
    slide: Glide,
    /// `true` mientras se arrastra por los puntos.
    scrubbing: bool,
    last_frame: Option<f64>,
}

impl DotsDemo {
    fn props(&self) -> PageDotsProps {
        PageDotsProps {
            screen: SCREEN,
            total: PAGES,
            current: self.current,
        }
    }

    /// Desplazamiento que lleva los puntos al centro de la demo.
    fn offset(size: (f32, f32)) -> (f32, f32) {
        (
            (size.0 / 2.0 - SCREEN.width / 2.0).round(),
            (size.1 / 2.0 - launchpad::dots_center_y(SCREEN.height)).round(),
        )
    }

    fn go(&mut self, page: usize) {
        self.current = page;
        self.flow.go(page);
        self.first = window_first(self.first, page, PAGES);
        self.slide.set_target(self.first as f32 * 100.0);
    }

    /// La primera página visible, a medio deslizar.
    fn shown_first(&self) -> f32 {
        self.slide.value() / 100.0
    }

    fn paint_dots(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        let props = self.props();
        glass::paint(ctx, control_capsule(&props), self.dark)?;
        let first = self.shown_first();
        for mut dot in control_dots(&self.theme, &props, first) {
            // En líquido, el activo es la gota: todos los puntos van apagados.
            if self.liquid {
                dot.color = self.theme.launchpad.dot_inactive;
            }
            paint_dot(ctx, &dot)?;
        }
        if self.liquid {
            let look = Panel {
                bounds: control_capsule(&props),
                corner_radius: 0.0,
                border_width: 0.0,
                tint: self.theme.launchpad.dot_active,
                border: self.theme.launchpad.dot_active,
            };
            paint_fluid(ctx, &drop_outlines(&props, first, &self.flow), &look, None)?;
        }
        Ok(())
    }
}

impl Demo for DotsDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = theme(self.dark);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let (dx, dy) = Self::offset(size);
        ctx.save();
        let painted = ctx
            .translate(f64::from(dx), f64::from(dy))
            .and_then(|()| self.paint_dots(ctx));
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (dx, dy) = Self::offset(size);
        let props = self.props();
        let capsule = control_capsule(&props);
        let first = self.shown_first();
        match input {
            Input::Down { x, y } if contains(&capsule, x - dx, y - dy) => {
                self.scrubbing = true;
                self.go(control_page(&props, first, x - dx));
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => {
                let over = contains(&capsule, x - dx, y - dy);
                if self.scrubbing {
                    self.go(control_page(&props, first, x - dx));
                }
                Response {
                    redraw: self.scrubbing,
                    pointer: over || self.scrubbing,
                }
            }
            Input::Up { .. } | Input::Leave => {
                self.scrubbing = false;
                Response::default()
            }
            Input::Key { key } => {
                let page = match key.as_str() {
                    "ArrowRight" => (self.current + 1).min(PAGES - 1),
                    "ArrowLeft" => self.current.saturating_sub(1),
                    _ => return Response::default(),
                };
                self.go(page);
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32);
        let flowing = self.flow.tick(seconds);
        let sliding = self.slide.tick(seconds);
        let moving = flowing || sliding;
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.liquid = match id {
            "cristal" => false,
            "liquido" => true,
            _ => return false,
        };
        self.flow = DotFlow::at(self.current);
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let dark = site_is_dark();
    run(DotsDemo {
        theme: theme(dark),
        dark,
        liquid: false,
        current: START,
        flow: DotFlow::at(START),
        first: START_FIRST,
        slide: Glide::at(START_FIRST as f32 * 100.0),
        scrubbing: false,
        last_frame: None,
    })
}

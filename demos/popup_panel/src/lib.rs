//! Demo del popover: pulsa el evento para abrirlo y fuera para cerrarlo.
//! Arrástralo para despegarlo; entonces solo se cierra con su ✕. Con el
//! teclado, Enter lo abre o cierra y Escape lo cierra.

mod event;

use dokka_liquid::{Bounce, Glide};
use dokka_popup_panel::{
    POPOVER_HEADER, Popover, popover_beside, popover_close, popover_detached, popover_outline,
};
use dokka_scene::{Color, Panel, Rect, Shadow, Size, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_fluid, paint_panel, paint_text, paint_wallpaper, run,
    site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// El evento del calendario que abre el popover.
const EVENT: (f32, f32) = (98.0, 126.0);
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 80),
    blur: 34.0,
    offset: (0.0, 12.0),
};
/// Lo que hay que mover el ratón para despegarlo.
const DETACH_AFTER: f32 = 5.0;

/// El cristal del popover y sus tarjetas en claro u oscuro.
fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.panel.background = Color::rgba(255, 255, 255, 22);
        theme.panel.text = Color::rgba(255, 255, 255, 255);
    } else {
        theme.panel.background = Color::rgba(255, 255, 255, 235);
        theme.panel.text = Color::rgba(20, 20, 22, 255);
    }
    theme
}

fn glass(dark: bool, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: 0.0,
        border_width: 1.0,
        tint: if dark {
            Color::rgba(38, 34, 40, 205)
        } else {
            Color::rgba(244, 244, 246, 205)
        },
        border: Color::rgba(255, 255, 255, if dark { 80 } else { 255 }),
    }
}

/// El hilo gris que separa el cristal de lo de detrás.
fn thread(ctx: &CanvasRenderingContext2d, outline: &[(f32, f32)]) {
    ctx.begin_path();
    for (index, point) in outline.iter().enumerate() {
        let (x, y) = (f64::from(point.0), f64::from(point.1));
        if index == 0 {
            ctx.move_to(x, y);
        } else {
            ctx.line_to(x, y);
        }
    }
    ctx.close_path();
    ctx.set_line_width(0.8);
    ctx.set_stroke_style_str("rgba(0, 0, 0, 0.22)");
    ctx.stroke();
}

/// El botón pulsado y lo que se va a hacer al soltar o mover.
#[derive(Clone, Copy)]
struct Press {
    at: (f32, f32),
    /// Dónde quedó la esquina del popover respecto al cursor.
    grip: (f32, f32),
}

struct PopoverDemo {
    theme: Theme,
    dark: bool,
    open: bool,
    /// Esquina del popover despegado (con su cabecera).
    detached: Option<(f32, f32)>,
    /// Cuánto ha salido, de 0 a 1.
    grow: Bounce,
    /// Alto de la cabecera, en centésimas.
    header: Glide,
    press: Option<Press>,
    last_frame: Option<f64>,
}

impl PopoverDemo {
    fn event(size: (f32, f32)) -> Rect {
        let whole = EVENT.0 + 15.0 + event::SIZE.width;
        Rect {
            x: ((size.0 - whole) / 2.0).max(8.0).round(),
            y: ((size.1 - EVENT.1) / 2.0).round(),
            width: EVENT.0,
            height: EVENT.1,
        }
    }

    fn header_height(&self) -> f32 {
        self.header.value() / 100.0
    }

    fn popover(&self, size: (f32, f32)) -> Popover {
        match self.detached {
            Some((x, y)) => popover_detached(
                Size {
                    height: event::SIZE.height + self.header_height(),
                    ..event::SIZE
                },
                x,
                y,
            ),
            None => popover_beside(
                event::SIZE,
                Self::event(size),
                Size {
                    width: size.0,
                    height: size.1,
                },
            ),
        }
    }

    fn set_open(&mut self, open: bool) {
        self.open = open;
        if open {
            self.detached = None;
            self.header = Glide::at(0.0);
            self.grow = Bounce::at(0.0);
        }
        self.grow.set_target(if open { 1.0 } else { 0.0 });
    }

    fn paint_event(&self, ctx: &CanvasRenderingContext2d, rect: Rect) -> Result<(), JsValue> {
        let color = Color::rgba(0xe2, 0x33, 0xe8, 255);
        paint_panel(
            ctx,
            &Panel {
                bounds: rect,
                corner_radius: 8.0,
                border_width: 0.0,
                tint: color,
                border: color,
            },
        )?;
        for (content, offset, bold) in [
            ("Reunión de", 17.0, true),
            ("diseño", 33.0, true),
            ("2 – 4 p. m.", 52.0, false),
        ] {
            paint_text(
                ctx,
                &Text {
                    x: rect.x + 9.0,
                    center_y: rect.y + offset,
                    content: content.to_owned(),
                    size: 13.0,
                    is_bold: bold,
                    color: Color::rgba(255, 255, 255, 255),
                    align: TextAlign::Left,
                },
            )?;
        }
        Ok(())
    }

    /// El popover, creciendo desde su punta.
    fn paint_popover(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let progress = self.grow.value();
        if progress <= 0.01 {
            return Ok(());
        }
        let popover = self.popover(size);
        let bounds = popover.bounds;
        let origin = popover.pointer.map_or(
            (
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            ),
            |p| (p.center_x, p.center_y),
        );
        let scale = f64::from(0.4 + 0.6 * progress);
        ctx.set_global_alpha(f64::from((progress * 1.6).min(1.0)));
        ctx.translate(f64::from(origin.0), f64::from(origin.1))?;
        ctx.scale(scale, scale)?;
        ctx.translate(-f64::from(origin.0), -f64::from(origin.1))?;

        let outline = popover_outline(bounds, popover.pointer);
        let look = glass(self.dark, bounds);
        paint_fluid(ctx, std::slice::from_ref(&outline), &look, Some(&SHADOW))?;
        thread(ctx, &outline);
        let header = if self.detached.is_some() {
            self.header_height()
        } else {
            0.0
        };
        // La cabecera aparece al crecer: se recorta lo que aún no cabe.
        if header > POPOVER_HEADER * 0.6 {
            event::header(ctx, &self.theme, bounds)?;
        }
        let top = bounds.y + dokka_popup_panel::POPOVER_INSET + header;
        event::content(ctx, &self.theme, bounds, top)
    }
}

impl Demo for PopoverDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = theme(self.dark);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        self.paint_event(ctx, Self::event(size))?;
        ctx.save();
        let painted = self.paint_popover(ctx, size);
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let popover = self.popover(size);
        let over = |x: f32, y: f32| self.open && contains(&popover.bounds, x, y);
        let event = Self::event(size);
        let redraw = Response {
            redraw: true,
            pointer: false,
        };
        match input {
            Input::Down { x, y } => {
                let close = popover_close(popover.bounds);
                if over(x, y) && self.detached.is_some() && contains(&close, x, y) {
                    self.set_open(false);
                } else if over(x, y) {
                    self.press = Some(Press {
                        at: (x, y),
                        grip: (popover.bounds.x - x, popover.bounds.y - y),
                    });
                } else if contains(&event, x, y) {
                    self.set_open(!self.open || self.detached.is_some());
                } else if self.detached.is_none() {
                    self.set_open(false);
                }
                redraw
            }
            Input::Move { x, y } => {
                let Some(mut press) = self.press else {
                    let close =
                        self.detached.is_some() && contains(&popover_close(popover.bounds), x, y);
                    return Response {
                        redraw: false,
                        pointer: close || contains(&event, x, y),
                    };
                };
                if self.detached.is_none() {
                    if (x - press.at.0).hypot(y - press.at.1) < DETACH_AFTER {
                        return Response::default();
                    }
                    // La cabecera crece hacia arriba: el contenido no se mueve.
                    press.grip.1 -= POPOVER_HEADER;
                    self.press = Some(press);
                    self.header.set_target(POPOVER_HEADER * 100.0);
                }
                let most_x = (size.0 - event::SIZE.width).max(0.0);
                let most_y = (size.1 - event::SIZE.height - POPOVER_HEADER).max(0.0);
                self.detached = Some((
                    (x + press.grip.0).clamp(0.0, most_x),
                    (y + press.grip.1).clamp(0.0, most_y),
                ));
                redraw
            }
            Input::Up { .. } | Input::Leave => {
                self.press = None;
                Response::default()
            }
            Input::Key { key } => {
                match key.as_str() {
                    "Enter" | " " => self.set_open(!self.open),
                    "Escape" => self.set_open(false),
                    _ => return Response::default(),
                }
                redraw
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32);
        let growing = self.grow.tick(seconds);
        let heading = self.header.tick(seconds);
        let moving = growing || heading;
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let dark = site_is_dark();
    run(PopoverDemo {
        theme: theme(dark),
        dark,
        open: true,
        detached: None,
        grow: Bounce::at(1.0),
        header: Glide::at(0.0),
        press: None,
        last_frame: None,
    })
}

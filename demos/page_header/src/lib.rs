//! Demo de la cabecera de página: la X de la esquina la cierra.

use std::sync::Arc;

use dokka_page_header::{
    Liquid, PageHeader, RoundButtonProps, page_header, page_header_close_bounds,
    page_header_height, round_button_hit,
};
use dokka_scene::{Color, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_drop, paint_icon, paint_panel, paint_shadow,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 468.0;
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 45),
    blur: 10.0,
    offset: (0.0, 3.0),
};

/// Dónde va la cabecera, centrada.
fn header_bounds(size: (f32, f32)) -> Rect {
    let width = WIDTH.min(size.0 - PAD * 4.0);
    Rect {
        x: (size.0 - width) / 2.0,
        y: (size.1 - page_header_height()) / 2.0,
        width,
        height: page_header_height(),
    }
}

fn close_bounds(size: (f32, f32)) -> Rect {
    let header = header_bounds(size);
    page_header_close_bounds(header.x, header.y, header.width)
}

/// Fondo de la ventana de ajustes donde vive la pieza.
fn stage(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    size: (f32, f32),
) -> Result<(), JsValue> {
    paint_backdrop(ctx, size.0, size.1);
    paint_panel(
        ctx,
        &Panel {
            bounds: Rect {
                x: bounds.x - PAD,
                y: bounds.y - PAD,
                width: bounds.width + PAD * 2.0,
                height: bounds.height + PAD * 2.0,
            },
            corner_radius: 20.0,
            border_width: 1.0,
            tint: theme.settings.window,
            border: theme.settings.window_border,
        },
    )
}

struct HeaderDemo {
    theme: SiteTheme,
    closed: bool,
    over_close: bool,
    motion: Liquid,
    last_frame: Option<f64>,
}

impl HeaderDemo {
    fn paint_header(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let theme = &self.theme;
        let bounds = header_bounds(size);
        stage(ctx, theme, bounds, size)?;
        let header = PageHeader {
            color: theme.settings.badge[0],
            glyph: Arc::new(dokka_icons::settings_general_icon(
                theme.settings.row_text_selected,
            )),
            title: "General",
            help: [
                "Ajustes generales de tu equipo:",
                "actualizaciones, almacenamiento y más.",
            ],
            close: Some(RoundButtonProps::default()),
        };
        let parts = page_header(theme, bounds.x, bounds.y, bounds.width, &header);
        for panel in &parts.panels {
            paint_panel(ctx, panel)?;
        }
        paint_icon(ctx, &parts.icon)?;
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        let Some((mut panel, mut icon)) = parts.close else {
            return Ok(());
        };
        // El botón redondo, de cristal: crece al pulsarlo y vuelve.
        let rest = close_bounds(size);
        self.motion.apply(rest, &mut panel);
        self.motion.apply_icon(rest, &mut icon);
        self.motion.glass(&mut panel);
        paint_shadow(ctx, &panel, &SHADOW)?;
        paint_drop(ctx, &panel)?;
        paint_icon(ctx, &icon)
    }
}

impl Demo for HeaderDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        if !self.closed {
            return self.paint_header(ctx, size);
        }
        paint_backdrop(ctx, size.0, size.1);
        paint_text(
            ctx,
            &Text {
                x: size.0 / 2.0,
                center_y: size.1 / 2.0,
                content: "Cabecera cerrada. Pulsa para volver a verla.".to_owned(),
                size: 13.0,
                is_bold: false,
                color: Color::rgba(142, 146, 156, 255),
                align: TextAlign::Center,
            },
        )
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let rest = close_bounds(size);
        let before = (self.closed, self.motion);
        match input {
            Input::Move { x, y } => {
                self.over_close = !self.closed && round_button_hit(rest, x, y);
                self.motion.hover(self.over_close);
                self.motion.drag(x, y);
            }
            Input::Down { x, y } => {
                if self.closed {
                    (self.closed, self.motion) = (false, Liquid::default());
                } else if round_button_hit(rest, x, y) {
                    self.motion.press(x, y);
                }
            }
            Input::Up { x, y } => {
                if self.motion.is_held() {
                    self.motion.release(rest, x, y);
                    self.closed = round_button_hit(rest, x, y);
                    self.over_close = false;
                }
            }
            Input::Leave => {
                self.over_close = false;
                self.motion.release(rest, f32::MIN, f32::MIN);
                self.motion.hover(false);
            }
            Input::Key { key } if key == "Escape" => self.closed = true,
            _ => {}
        }
        Response {
            redraw: before != (self.closed, self.motion),
            pointer: self.over_close || self.closed,
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        self.motion.tick(seconds)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(HeaderDemo {
        theme: SiteTheme::new(),
        closed: false,
        over_close: false,
        motion: Liquid::default(),
        last_frame: None,
    })
}

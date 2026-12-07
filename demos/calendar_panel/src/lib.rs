//! Demo del calendario: la píldora cambia de mes; el día de hoy va marcado.

use dokka_calendar_panel::{
    CalendarMonth, Liquid, calendar_hovered, calendar_month, calendar_panel, calendar_pill_props,
    calendar_size, calendar_step,
};
use dokka_nav_pill::{NavHalf, NavPillIcons};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_backdrop, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct CalendarDemo {
    theme: Theme,
    icons: NavPillIcons,
    today: (u16, u16, u16),
    offset: i32,
    hovered: Option<NavHalf>,
    liquid: Liquid,
    last_frame: Option<f64>,
}

impl CalendarDemo {
    fn bounds(size: (f32, f32)) -> dokka_scene::Rect {
        centered(calendar_size(), size)
    }

    fn month(&self) -> CalendarMonth {
        calendar_month(self.today, self.offset, true)
    }
}

impl Demo for CalendarDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(calendar_size().height + 96.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let bounds = Self::bounds(size);
        let mut pill = calendar_pill_props(bounds, self.hovered);
        pill.liquid = self.liquid;
        let overlay = calendar_panel(&self.theme, &self.icons, bounds, &self.month(), &pill);
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        let rest = calendar_pill_props(bounds, None).bounds;
        let before = (self.liquid, self.offset, self.hovered);
        match input {
            Input::Move { x, y } => {
                self.hovered = calendar_hovered(bounds, x, y);
                self.liquid.hover(self.hovered.is_some());
                self.liquid.drag(x, y);
            }
            Input::Down { x, y } => {
                if calendar_hovered(bounds, x, y).is_some() {
                    self.liquid.press(x, y);
                }
            }
            // Cambia de mes al soltar sobre la píldora.
            Input::Up { x, y } => {
                if self.liquid.release(rest, x, y)
                    && let Some(offset) = calendar_step(self.offset, bounds, x, y)
                {
                    self.offset = offset;
                }
            }
            Input::Leave => {
                self.hovered = None;
                self.liquid.release(rest, f32::MIN, f32::MIN);
                self.liquid.hover(false);
            }
            _ => {}
        }
        Response {
            redraw: before != (self.liquid, self.offset, self.hovered),
            pointer: self.hovered.is_some() || self.liquid.is_held(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        self.liquid.tick(seconds)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let now = js_sys::Date::new_0();
    let today = (
        now.get_full_year() as u16,
        now.get_month() as u16 + 1,
        now.get_date() as u16,
    );
    let theme = dokka_theme::light();
    run(CalendarDemo {
        icons: NavPillIcons::new(&theme),
        theme,
        today,
        offset: 0,
        hovered: None,
        liquid: Liquid::default(),
        last_frame: None,
    })
}

//! Demo del calendario: la píldora cambia de mes; el día de hoy va marcado.

use dokka_calendar_panel::{
    CalendarMonth, calendar_hovered, calendar_month, calendar_panel, calendar_pill_props,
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
        let pill = calendar_pill_props(bounds, self.hovered);
        let overlay = calendar_panel(&self.theme, &self.icons, bounds, &self.month(), &pill);
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        match input {
            Input::Move { x, y } => {
                let hovered = calendar_hovered(bounds, x, y);
                let changed = hovered != self.hovered;
                self.hovered = hovered;
                Response {
                    redraw: changed,
                    pointer: hovered.is_some(),
                }
            }
            Input::Down { x, y } => {
                if let Some(offset) = calendar_step(self.offset, bounds, x, y) {
                    self.offset = offset;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Leave => Response {
                redraw: self.hovered.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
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
    })
}

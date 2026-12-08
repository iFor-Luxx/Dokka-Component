//! Demo del calendario del reloj: la píldora cambia de mes, el título abre las
//! ruedas de mes y año y se elige el día. Con el teclado, las flechas mueven el
//! día y Escape cierra las ruedas.

use dokka_calendar_panel::{
    CALENDAR_WIDTH, CalendarHit, CalendarProps, Date, Liquid, MONTH_WIDTHS, NavHalf, NavPillIcons,
    Parts, WHEEL_HEIGHT, Wheel, calendar_hit, calendar_hovered, calendar_month, calendar_nav_pill,
    calendar_panel, calendar_wheels_center, wheel_column_at, wheel_offset,
};
use dokka_scene::{Color, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_icon, paint_panel, paint_shadow,
    paint_text_optical, paint_text_squashed, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Alto de un mes de cinco semanas. Se centra con él para que la píldora no se
/// mueva al pasar a un mes más largo o más corto.
const CENTERED: f32 = 326.0;
/// Alto de un mes de seis semanas.
const LONGEST: f32 = 377.0;
const FIRST_YEAR: u16 = 2000;

struct CalendarDemo {
    theme: Theme,
    icons: NavPillIcons,
    today: Date,
    selected: Date,
    shown: (u16, u16),
    month_open: bool,
    wheels: [Wheel; 2],
    years: Vec<String>,
    focused: usize,
    hovered: Option<NavHalf>,
    nav: Liquid,
    last_frame: Option<f64>,
}

fn paint(ctx: &CanvasRenderingContext2d, parts: &Parts) -> Result<(), JsValue> {
    if let Some(wheel) = &parts.wheel {
        paint_panel(ctx, &wheel.band)?;
        for (text, squash) in wheel.texts.iter().zip(&wheel.squash) {
            paint_text_squashed(ctx, text, *squash)?;
        }
    }
    for panel in &parts.panels {
        paint_panel(ctx, panel)?;
    }
    for text in &parts.texts {
        paint_text_optical(ctx, text)?;
    }
    for icon in &parts.icons {
        paint_icon(ctx, icon)?;
    }
    Ok(())
}

/// Esquina del calendario. En un marco bajo (la portada) sube para que quepa
/// un mes de seis semanas.
fn origin(size: (f32, f32)) -> (f32, f32) {
    let top = ((size.1 - CENTERED) / 2.0)
        .min(size.1 - LONGEST - 3.0)
        .max(0.0);
    (((size.0 - CALENDAR_WIDTH) / 2.0).round(), top.round())
}

/// El mes que está a `step` meses del que se ve.
fn shift(shown: (u16, u16), step: i32) -> (u16, u16) {
    let months = i32::from(shown.0) * 12 + i32::from(shown.1) - 1 + step;
    (
        months.div_euclid(12) as u16,
        months.rem_euclid(12) as u16 + 1,
    )
}

impl CalendarDemo {
    fn props(&self) -> CalendarProps<'_> {
        let [month, year] = &self.wheels;
        CalendarProps {
            shown: self.shown,
            selected: self.selected,
            today: self.today,
            monday_first: true,
            wheels: self.month_open.then_some((month, year, &self.years[..])),
            opacity: 1.0,
            hovered: self.hovered,
            liquid: self.nav,
        }
    }

    fn toggle_wheels(&mut self) {
        self.month_open = !self.month_open;
        self.hovered = None;
        if self.month_open {
            let year = usize::from(self.shown.0.saturating_sub(FIRST_YEAR));
            self.wheels = [
                Wheel::new(12, true, usize::from(self.shown.1.saturating_sub(1))),
                Wheel::new(self.years.len(), false, year),
            ];
        }
    }

    fn column_at(&mut self, size: (f32, f32), x: f32, y: f32) -> Option<(&mut Wheel, usize)> {
        if !self.month_open {
            return None;
        }
        let (left, top) = origin(size);
        let center = calendar_wheels_center(left, top);
        let index = wheel_column_at(center.0, &MONTH_WIDTHS, x)
            .filter(|_| (y - center.1).abs() < WHEEL_HEIGHT / 2.0)?;
        self.wheels.get_mut(index).map(|wheel| (wheel, index))
    }

    fn down(&mut self, size: (f32, f32), x: f32, y: f32) {
        if let Some((wheel, index)) = self.column_at(size, x, y) {
            wheel.press(y);
            self.focused = index;
            return;
        }
        let (left, top) = origin(size);
        match calendar_hit(left, top, &self.props(), x, y) {
            Some(CalendarHit::Title) => self.toggle_wheels(),
            Some(CalendarHit::Previous | CalendarHit::Next) => self.nav.press(x, y),
            Some(CalendarHit::Day(day)) => self.selected = (self.shown.0, self.shown.1, day),
            None => {}
        }
    }

    fn key(&mut self, key: &str) -> bool {
        if self.month_open {
            let current = self.focused.min(1);
            match key {
                "Escape" | "Enter" => self.toggle_wheels(),
                "ArrowLeft" => self.focused = 0,
                "ArrowRight" => self.focused = 1,
                "ArrowUp" | "ArrowDown" => {
                    if let Some(wheel) = self.wheels.get_mut(current) {
                        wheel.step(if key == "ArrowUp" { -1 } else { 1 });
                    }
                }
                _ => return false,
            }
            return true;
        }
        let step: i32 = match key {
            "ArrowLeft" => -1,
            "ArrowRight" => 1,
            "ArrowUp" => -7,
            "ArrowDown" => 7,
            _ => return false,
        };
        // El día se mueve entre meses sin salirse del calendario.
        let (mut year, mut month, day) = self.selected;
        let mut day = i32::from(day) + step;
        let length = |year, month| i32::from(calendar_month((year, month, 1), 0, true).days);
        if day < 1 {
            (year, month) = shift((year, month), -1);
            day += length(year, month);
        } else if day > length(year, month) {
            day -= length(year, month);
            (year, month) = shift((year, month), 1);
        }
        self.selected = (year, month, day as u16);
        self.shown = (year, month);
        true
    }
}

impl Demo for CalendarDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(470.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (x, y) = origin(size);
        let panel = calendar_panel(&self.theme, &self.icons, x, y, &self.props());
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 48),
            blur: 44.0,
            offset: (0.0, 10.0),
        };
        paint_shadow(ctx, &panel.card, &shadow)?;
        paint_panel(ctx, &panel.card)?;
        paint(ctx, &panel.parts)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (left, top) = origin(size);
        let dragging = self.wheels.iter().any(Wheel::is_dragging);
        let mut redraw = true;
        match input {
            Input::Down { x, y } => self.down(size, x, y),
            Input::Move { x, y } => {
                self.wheels.iter_mut().for_each(|wheel| wheel.drag(y));
                let before = self.hovered;
                self.hovered = calendar_hovered(left, top, x, y).filter(|_| !self.month_open);
                self.nav.hover(self.hovered.is_some());
                self.nav.drag(x, y);
                redraw = dragging || before != self.hovered || self.nav.is_held();
            }
            Input::Up { x, y } => {
                let center = calendar_wheels_center(left, top).1;
                let offset = wheel_offset(center, y);
                self.wheels
                    .iter_mut()
                    .for_each(|wheel| wheel.release(offset));
                if self.nav.release(calendar_nav_pill(left, top), x, y) {
                    match calendar_hovered(left, top, x, y) {
                        Some(NavHalf::Previous) => self.shown = shift(self.shown, -1),
                        Some(NavHalf::Next) => self.shown = shift(self.shown, 1),
                        None => {}
                    }
                }
            }
            Input::Leave => {
                self.hovered = None;
                self.nav.cancel();
                self.nav.hover(false);
                self.wheels.iter_mut().for_each(|wheel| wheel.release(0.0));
            }
            Input::Wheel { x, y, delta } => {
                if let Some((wheel, _)) = self.column_at(size, x, y) {
                    wheel.step(delta.signum() as i32);
                }
            }
            Input::Key { key } => redraw = self.key(&key),
        }
        Response {
            redraw,
            pointer: dragging || self.hovered.is_some(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let mut moving = self.nav.tick(seconds);
        if self.month_open {
            for wheel in &mut self.wheels {
                moving |= !wheel.is_empty() && wheel.tick(seconds);
            }
            let [month, year] = &self.wheels;
            self.shown = (FIRST_YEAR + year.index() as u16, month.index() as u16 + 1);
        }
        moving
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
    let demo = CalendarDemo {
        icons: NavPillIcons::new(&theme),
        theme,
        today,
        selected: today,
        shown: (today.0, today.1),
        month_open: false,
        wheels: [Wheel::default(); 2],
        years: (FIRST_YEAR..FIRST_YEAR + 100)
            .map(|year| year.to_string())
            .collect(),
        focused: 0,
        hovered: None,
        nav: Liquid::default(),
        last_frame: None,
    };
    run(demo)
}

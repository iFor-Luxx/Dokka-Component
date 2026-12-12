//! Demo de las ruedas, solo la hora o fecha y hora: arrastra o lanza una columna, toca una opción o usa la
//! rueda del ratón. Con el teclado, izquierda y derecha cambian de columna y
//! arriba y abajo giran.

use dokka_date_picker::{ROW_HEIGHT, date_picker_card, date_picker_row, time_label};
use dokka_scene::{Divider, Rect};
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_liquid_glass, paint_panel,
    paint_text, paint_text_squashed, run, site_is_dark,
};
use dokka_wheel_picker::{
    WHEEL_HEIGHT, Wheel, WheelColumn, wheel_column_at, wheel_columns, wheel_offset,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const MONTHS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];
/// Anchos de hora, minuto y mitad del día, y de día, mes, año, hora y minuto.
const TIME_WIDTHS: [f32; 3] = [64.0, 70.0, 78.0];
const DATE_WIDTHS: [f32; 5] = [44.0, 62.0, 72.0, 48.0, 48.0];
/// Identificadores de las formas, como los pide el sitio.
const STYLES: [&str; 2] = ["hora", "fecha"];
const CARD_WIDTH: f32 = 330.0;
const CARD_TOP: f32 = 24.0;
const CARD_HEIGHT: f32 = ROW_HEIGHT + WHEEL_HEIGHT + 10.0;

struct WheelDemo {
    theme: SiteTheme,
    time_items: [Vec<String>; 3],
    time: [Wheel; 3],
    date_items: [Vec<String>; 5],
    date: [Wheel; 5],
    tab: usize,
    focused: usize,
    last_frame: Option<f64>,
}

fn card(size: (f32, f32)) -> Rect {
    Rect {
        x: (size.0 - CARD_WIDTH) / 2.0,
        y: CARD_TOP,
        width: CARD_WIDTH,
        height: CARD_HEIGHT,
    }
}

/// Centro de las ruedas.
fn center(size: (f32, f32)) -> (f32, f32) {
    (size.0 / 2.0, CARD_TOP + ROW_HEIGHT + WHEEL_HEIGHT / 2.0)
}

impl WheelDemo {
    /// Los días dependen del mes y del año.
    fn fit_days(&mut self) {
        let year = self.date[2].index();
        let days = match self.date[1].index() {
            3 | 5 | 8 | 10 => 30,
            1 if year.is_multiple_of(4) => 29,
            1 => 28,
            _ => 31,
        };
        if days != self.date[0].len() {
            self.date_items[0] = (1..=days).map(|day| day.to_string()).collect();
            self.date[0].resize(days);
        }
    }

    /// Las columnas a la vista y sus anchos.
    fn shown(&mut self) -> (&mut [Wheel], &'static [f32]) {
        if self.tab == 0 {
            (&mut self.time, &TIME_WIDTHS)
        } else {
            (&mut self.date, &DATE_WIDTHS)
        }
    }

    fn column(&mut self, size: (f32, f32), x: f32, y: f32) -> Option<(&mut Wheel, usize)> {
        let (cx, cy) = center(size);
        let (wheels, widths) = self.shown();
        let index =
            wheel_column_at(cx, widths, x).filter(|_| (y - cy).abs() < WHEEL_HEIGHT / 2.0)?;
        wheels.get_mut(index).map(|wheel| (wheel, index))
    }

    fn title(&self) -> (&'static str, String) {
        if self.tab == 0 {
            let [hour, minute, half] = &self.time;
            let hour = (hour.index() as u16 + 1) % 12 + 12 * half.index() as u16;
            return ("Hora", time_label(hour, minute.index() as u16));
        }
        let [day, month, _, hour, minute] = &self.date;
        let value = format!(
            "{} {} {:02}:{:02}",
            day.index() + 1,
            MONTHS.get(month.index()).unwrap_or(&""),
            hour.index(),
            minute.index()
        );
        ("Fecha", value)
    }

    fn columns(&self) -> Vec<WheelColumn<'_>> {
        let (items, wheels, widths): (&[Vec<String>], &[Wheel], &[f32]) = if self.tab == 0 {
            (&self.time_items, &self.time, &TIME_WIDTHS)
        } else {
            (&self.date_items, &self.date, &DATE_WIDTHS)
        };
        items
            .iter()
            .zip(wheels)
            .zip(widths)
            .map(|((items, wheel), width)| WheelColumn {
                items,
                wheel,
                width: *width,
            })
            .collect()
    }
}

impl Demo for WheelDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(CARD_TOP + CARD_HEIGHT + 40.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        paint_backdrop(ctx, size.0, size.1);
        let card = card(size);
        paint_liquid_glass(ctx, &date_picker_card(&self.theme, card), site_is_dark())?;
        let row = Rect {
            height: ROW_HEIGHT,
            ..card
        };
        let (label, value) = self.title();
        let parts = date_picker_row(&self.theme, row, label, Some(&value), true);
        for panel in &parts.panels {
            paint_panel(ctx, panel)?;
        }
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        let line = Rect {
            x: row.x + 18.0,
            y: row.y + row.height,
            width: row.width - 18.0,
            height: 1.0,
        };
        let color = self.theme.settings.divider;
        paint_divider(
            ctx,
            &Divider {
                bounds: line,
                color,
            },
        );
        let (cx, cy) = center(size);
        let wheels = wheel_columns(&self.theme, cx, cy, &self.columns());
        paint_panel(ctx, &wheels.band)?;
        for (text, squash) in wheels.texts.iter().zip(&wheels.squash) {
            paint_text_squashed(ctx, text, *squash)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (_, cy) = center(size);
        let mut redraw = true;
        let mut pointer = self.shown().0.iter().any(Wheel::is_dragging);
        match input {
            Input::Down { x, y } => {
                if let Some((wheel, index)) = self.column(size, x, y) {
                    wheel.press(y);
                    self.focused = index;
                    pointer = true;
                }
            }
            Input::Move { x, y } => {
                self.shown().0.iter_mut().for_each(|wheel| wheel.drag(y));
                redraw = pointer;
                pointer |= self.column(size, x, y).is_some();
            }
            Input::Up { y, .. } => {
                let offset = wheel_offset(cy, y);
                let wheels = self.shown().0.iter_mut();
                wheels.for_each(|wheel| wheel.release(offset));
                pointer = false;
            }
            Input::Leave => {
                let wheels = self.shown().0.iter_mut();
                wheels.for_each(|wheel| wheel.release(0.0));
                pointer = false;
            }
            Input::Wheel { x, y, delta } => {
                if let Some((wheel, _)) = self.column(size, x, y) {
                    wheel.step(delta.signum() as i32);
                }
            }
            Input::Key { key } => {
                let focused = self.focused;
                let (wheels, _) = self.shown();
                let last = wheels.len().saturating_sub(1);
                let next = match key.as_str() {
                    "ArrowLeft" => focused.saturating_sub(1),
                    "ArrowRight" => (focused + 1).min(last),
                    "ArrowUp" | "ArrowDown" => {
                        if let Some(wheel) = wheels.get_mut(focused.min(last)) {
                            wheel.step(if key == "ArrowUp" { -1 } else { 1 });
                        }
                        focused
                    }
                    _ => {
                        redraw = false;
                        focused
                    }
                };
                self.focused = next;
            }
        }
        Response { redraw, pointer }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let Some(tab) = STYLES.iter().position(|style| *style == id) else {
            return false;
        };
        (self.tab, self.focused) = (tab, 0);
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let mut moving = false;
        for wheel in self.time.iter_mut().chain(&mut self.date) {
            moving |= wheel.tick(seconds);
        }
        self.fit_days();
        moving
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let numbers = |from: u16, to: u16| (from..=to).map(|n| format!("{n:02}")).collect();
    run(WheelDemo {
        theme: SiteTheme::new(),
        time_items: [
            (1..=12).map(|hour: u16| hour.to_string()).collect(),
            numbers(0, 59),
            vec!["AM".to_owned(), "PM".to_owned()],
        ],
        // Las 8:00 PM.
        time: [
            Wheel::new(12, true, 7),
            Wheel::new(60, true, 0),
            Wheel::new(2, false, 1),
        ],
        date_items: [
            (1..=31).map(|day: u16| day.to_string()).collect(),
            MONTHS.iter().map(|month| (*month).to_owned()).collect(),
            (2000..=2099).map(|year: u16| year.to_string()).collect(),
            numbers(0, 23),
            numbers(0, 59),
        ],
        date: [
            Wheel::new(31, true, 6),
            Wheel::new(12, true, 11),
            Wheel::new(100, false, 26),
            Wheel::new(24, true, 9),
            Wheel::new(60, true, 30),
        ],
        tab: 0,
        focused: 0,
        last_frame: None,
    })
}

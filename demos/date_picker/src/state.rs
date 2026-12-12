//! Estado de la demo y lo que hace cada entrada.

use dokka_date_picker::{
    CalendarHit, CalendarProps, DATE_PICKER_WIDTH, Date, Glide, Lens, Liquid, MONTH_WIDTHS,
    MonthSlide, NavHalf, NavPillIcons, ROW_HEIGHT, Unfold, WHEEL_HEIGHT, Wheel, calendar_height,
    calendar_hit, calendar_hovered, calendar_nav_pill, calendar_wheels_center, date_add,
    date_picker_pill, month_shift, switch_touch, wheel_column_at, wheel_offset,
};
use dokka_date_picker::{date_label, time_label};
use dokka_scene::Rect;
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{Input, Response, contains};

use crate::field::Field;

/// Identificadores de las formas, como los pide el sitio.
const STYLES: [&str; 5] = ["compacto", "linea", "calendario", "hora", "campo"];
const CLOCK: usize = 2;
const TIME: usize = 3;
const FIELD: usize = 4;
/// Alto de un mes de seis semanas.
const LONGEST_CALENDAR: f32 = 377.0;
/// Anchos de las ruedas de la hora: hora, minuto y mitad del día.
pub(crate) const TIME_WIDTHS: [f32; 3] = [64.0, 70.0, 78.0];
/// Alto del calendario en un mes de cinco semanas. Se centra con él para que
/// las flechas no se muevan al cambiar a un mes más largo o más corto.
const CENTERED_CALENDAR: f32 = 326.0;
const FIRST_YEAR: u16 = 2000;

/// Ruedas a la vista, su centro y sus anchos.
type Shown<'a> = (&'a mut [Wheel], (f32, f32), &'static [f32]);

pub(crate) struct PickerDemo {
    pub(crate) theme: SiteTheme,
    pub(crate) icons: NavPillIcons,
    /// Píldora de mes: la mitad señalada y su movimiento.
    hovered: Option<NavHalf>,
    nav: Liquid,
    /// Mes que se va y sentido, mientras dura el cambio de mes.
    slide_from: Option<((u16, u16), bool)>,
    slide: Glide,
    pub(crate) today: Date,
    pub(crate) selected: Date,
    pub(crate) shown: (u16, u16),
    pub(crate) style: usize,
    pub(crate) field: Field,
    pub(crate) popover: Unfold,
    pub(crate) switch: Lens,
    pub(crate) inline: Glide,
    pub(crate) wheels_open: bool,
    pub(crate) drawer: Glide,
    /// Alto de lo abierto bajo la fila, con el que se centra el conjunto.
    below: Glide,
    pub(crate) month_open: bool,
    pub(crate) month_wheels: [Wheel; 2],
    pub(crate) time_wheels: [Wheel; 3],
    pub(crate) years: Vec<String>,
    focused: usize,
    last_frame: Option<f64>,
}

impl PickerDemo {
    pub(crate) fn new(today: Date) -> Self {
        let theme = SiteTheme::new();
        let mut demo = Self {
            icons: NavPillIcons::new(&theme),
            theme,
            hovered: None,
            nav: Liquid::default(),
            slide_from: None,
            slide: Glide::default(),
            today,
            // Empieza elegido otro día que hoy, para ver las dos marcas.
            selected: (today.0, today.1, if today.2 == 1 { 2 } else { 1 }),
            shown: (today.0, today.1),
            style: 0,
            field: Field::new(today),
            popover: Unfold::default(),
            switch: Lens::at(true),
            inline: Glide::default(),
            wheels_open: true,
            drawer: Glide::at(WHEEL_HEIGHT),
            below: Glide::default(),
            month_open: false,
            month_wheels: [Wheel::default(); 2],
            // Las 8:00 PM.
            time_wheels: [
                Wheel::new(12, true, 7),
                Wheel::new(60, true, 0),
                Wheel::new(2, false, 1),
            ],
            years: (FIRST_YEAR..FIRST_YEAR + 100)
                .map(|year| year.to_string())
                .collect(),
            focused: 0,
            last_frame: None,
        };
        demo.inline = Glide::at(demo.calendar_height());
        demo
    }

    pub(crate) fn calendar_height(&self) -> f32 {
        calendar_height(&self.calendar_props(1.0))
    }

    fn below_target(&self) -> f32 {
        match self.style {
            0 if self.popover.is_open() => CENTERED_CALENDAR,
            1 if self.switch.is_on() => CENTERED_CALENDAR,
            TIME if self.wheels_open => WHEEL_HEIGHT,
            _ => 0.0,
        }
    }

    /// La fila, colocada para que ella y lo abierto queden en el centro.
    pub(crate) fn row(&self, size: (f32, f32)) -> Rect {
        Rect {
            x: (size.0 - DATE_PICKER_WIDTH) / 2.0,
            y: (size.1 - ROW_HEIGHT - self.below.value()) / 2.0,
            width: DATE_PICKER_WIDTH,
            height: ROW_HEIGHT,
        }
    }

    /// Dónde queda el calendario flotante, ya abierto.
    pub(crate) fn popover_bounds(&self, size: (f32, f32)) -> Rect {
        let row = self.row(size);
        Rect {
            y: row.y + row.height + 1.0,
            height: self.calendar_height(),
            ..row
        }
    }

    /// Hora de 0 a 23 y minuto que marcan las ruedas.
    pub(crate) fn time(&self) -> (u16, u16) {
        let [hour, minute, half] = &self.time_wheels;
        let hour = (hour.index() as u16 + 1) % 12 + 12 * half.index() as u16;
        (hour, minute.index() as u16)
    }

    fn time_value(&self) -> String {
        let (hour, minute) = self.time();
        time_label(hour, minute)
    }

    pub(crate) fn calendar_props(&self, opacity: f32) -> CalendarProps<'_> {
        let [month, year] = &self.month_wheels;
        CalendarProps {
            shown: self.shown,
            selected: self.selected,
            today: self.today,
            monday_first: true,
            wheels: self.month_open.then_some((month, year, &self.years[..])),
            opacity,
            hovered: self.hovered,
            liquid: self.nav,
            slide: self.slide_from.map(|(from, forward)| MonthSlide {
                from,
                progress: self.slide.value() / 100.0,
                forward,
            }),
        }
    }

    /// Dónde está el calendario que se puede tocar ahora, si lo hay.
    fn calendar_origin(&self, size: (f32, f32)) -> Option<(f32, f32)> {
        let row = self.row(size);
        match self.style {
            0 if self.popover.is_open() => {
                let bounds = self.popover_bounds(size);
                Some((bounds.x, bounds.y))
            }
            1 if self.switch.is_on() => Some((row.x, row.y + row.height)),
            CLOCK => Some(Self::clock_origin(size)),
            _ => None,
        }
    }

    /// Esquina del calendario del reloj. En un marco bajo (la portada) sube
    /// para que quepa un mes de seis semanas.
    pub(crate) fn clock_origin(size: (f32, f32)) -> (f32, f32) {
        let top = ((size.1 - CENTERED_CALENDAR) / 2.0)
            .min(size.1 - LONGEST_CALENDAR - 3.0)
            .max(0.0);
        (((size.0 - DATE_PICKER_WIDTH) / 2.0).round(), top.round())
    }

    fn click_calendar(&mut self, hit: CalendarHit) {
        match hit {
            CalendarHit::Title => {
                self.month_open = !self.month_open;
                if self.month_open {
                    let year = usize::from(self.shown.0.saturating_sub(FIRST_YEAR));
                    self.month_wheels = [
                        Wheel::new(12, true, usize::from(self.shown.1.saturating_sub(1))),
                        Wheel::new(self.years.len(), false, year),
                    ];
                }
            }
            CalendarHit::Previous => self.turn_month(-1),
            CalendarHit::Next => self.turn_month(1),
            CalendarHit::Day(day) => self.selected = (self.shown.0, self.shown.1, day),
        }
    }

    /// Pasa al mes de al lado: el que se va sale deslizándose y el nuevo llega.
    fn turn_month(&mut self, step: i32) {
        self.slide_from = Some((self.shown, step > 0));
        self.slide = Glide::at(0.0);
        self.slide.set_target(100.0);
        self.shown = month_shift(self.shown, step);
    }

    /// Las ruedas a la vista, su centro y sus anchos.
    fn wheels(&mut self, size: (f32, f32)) -> Option<Shown<'_>> {
        if self.month_open
            && let Some((x, y)) = self.calendar_origin(size)
        {
            let center = calendar_wheels_center(x, y);
            return Some((&mut self.month_wheels, center, &MONTH_WIDTHS));
        }
        if self.style == TIME && self.wheels_open {
            let row = self.row(size);
            let center = (
                row.x + row.width / 2.0,
                row.y + row.height + WHEEL_HEIGHT / 2.0,
            );
            return Some((&mut self.time_wheels, center, &TIME_WIDTHS));
        }
        None
    }

    fn column_at(&mut self, size: (f32, f32), x: f32, y: f32) -> Option<(&mut Wheel, usize)> {
        let (wheels, center, widths) = self.wheels(size)?;
        let index = wheel_column_at(center.0, widths, x)
            .filter(|_| (y - center.1).abs() < WHEEL_HEIGHT / 2.0)?;
        wheels.get_mut(index).map(|wheel| (wheel, index))
    }

    fn down(&mut self, size: (f32, f32), x: f32, y: f32) {
        if let Some((wheel, index)) = self.column_at(size, x, y) {
            wheel.press(y);
            self.focused = index;
            return;
        }
        let row = self.row(size);
        if let Some((left, top)) = self.calendar_origin(size)
            && let Some(hit) = calendar_hit(left, top, &self.calendar_props(1.0), x, y)
        {
            // La píldora cambia de mes al soltar; lo demás, al tocar.
            if matches!(hit, CalendarHit::Previous | CalendarHit::Next) {
                self.nav.press(x, y);
            } else {
                self.click_calendar(hit);
            }
            return;
        }
        match self.style {
            0 if contains(&date_picker_pill(row, &date_label(self.selected)), x, y) => {
                self.popover.set(!self.popover.is_open());
                self.month_open = false;
            }
            // Tocar fuera lo cierra.
            0 if !contains(&self.popover_bounds(size), x, y) => {
                self.popover.set(false);
                self.month_open = false;
            }
            1 if contains(&switch_touch(row), x, y) => self.toggle_inline(),
            TIME if contains(&date_picker_pill(row, &self.time_value()), x, y) => {
                self.wheels_open = !self.wheels_open;
                self.drawer
                    .set_target(if self.wheels_open { WHEEL_HEIGHT } else { 0.0 });
            }
            _ => {}
        }
    }

    /// El sitio pide otra forma.
    pub(crate) fn choose(&mut self, id: &str) -> bool {
        let Some(style) = STYLES.iter().position(|style| *style == id) else {
            return false;
        };
        self.style = style;
        self.popover.set(false);
        self.month_open = false;
        // El del reloj se abre en hoy.
        if style == CLOCK {
            self.selected = self.today;
            self.shown = (self.today.0, self.today.1);
        }
        // Otra forma aparece ya centrada, sin deslizarse desde la anterior.
        self.below = Glide::at(self.below_target());
        true
    }

    fn toggle_inline(&mut self) {
        let on = !self.switch.is_on();
        self.switch.set(on);
        self.month_open = false;
    }

    fn key(&mut self, size: (f32, f32), key: &str) -> bool {
        if key == "Escape" {
            self.popover.set(false);
            self.month_open = false;
            return true;
        }
        if key == " " || key == "Enter" {
            match self.style {
                0 => self.popover.set(!self.popover.is_open()),
                1 => self.toggle_inline(),
                _ => return false,
            }
            return true;
        }
        let focused = self.focused;
        if let Some((wheels, _, _)) = self.wheels(size) {
            let last = wheels.len().saturating_sub(1);
            let current = focused.min(last);
            let next = match key {
                "ArrowLeft" => current.saturating_sub(1),
                "ArrowRight" => (current + 1).min(last),
                "ArrowUp" | "ArrowDown" => {
                    if let Some(wheel) = wheels.get_mut(current) {
                        wheel.step(if key == "ArrowUp" { -1 } else { 1 });
                    }
                    current
                }
                _ => return false,
            };
            self.focused = next;
            return true;
        }
        let days = match key {
            "ArrowLeft" => -1,
            "ArrowRight" => 1,
            "ArrowUp" => -7,
            "ArrowDown" => 7,
            _ => return false,
        };
        self.selected = date_add(self.selected, days);
        self.shown = (self.selected.0, self.selected.1);
        true
    }

    fn all_wheels(&mut self) -> impl Iterator<Item = &mut Wheel> {
        self.time_wheels.iter_mut().chain(&mut self.month_wheels)
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        if self.style == FIELD {
            let row = self.row(size);
            let (redraw, pointer) = self.field.input(input, row);
            return Response { redraw, pointer };
        }
        let mut redraw = true;
        let dragging = self.all_wheels().any(|wheel| wheel.is_dragging());
        match input {
            Input::Down { x, y } => self.down(size, x, y),
            Input::Move { x, y } => {
                let before = self.hovered;
                self.hovered = self
                    .calendar_origin(size)
                    .filter(|_| !self.month_open)
                    .and_then(|(left, top)| calendar_hovered(left, top, x, y));
                self.nav.hover(self.hovered.is_some());
                self.nav.drag(x, y);
                self.all_wheels().for_each(|wheel| wheel.drag(y));
                redraw = dragging || before != self.hovered || self.nav.is_held();
            }
            Input::Up { x, y } => {
                if let Some((left, top)) = self.calendar_origin(size)
                    && self.nav.release(calendar_nav_pill(left, top), x, y)
                {
                    match calendar_hovered(left, top, x, y) {
                        Some(NavHalf::Previous) => self.click_calendar(CalendarHit::Previous),
                        Some(NavHalf::Next) => self.click_calendar(CalendarHit::Next),
                        None => {}
                    }
                }
                let center = self.wheels(size).map_or(y, |(_, center, _)| center.1);
                let offset = wheel_offset(center, y);
                self.all_wheels().for_each(|wheel| wheel.release(offset));
            }
            Input::Leave => {
                self.hovered = None;
                self.nav.cancel();
                self.nav.hover(false);
                self.all_wheels().for_each(|wheel| wheel.release(0.0));
            }
            Input::Wheel { x, y, delta } => {
                if let Some((wheel, _)) = self.column_at(size, x, y) {
                    wheel.step(delta.signum() as i32);
                }
            }
            Input::Key { key } => redraw = self.key(size, &key),
        }
        Response {
            redraw,
            pointer: dragging || self.hovered.is_some(),
        }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let mut moving = self.popover.tick(seconds);
        moving |= self.field.tick(seconds);
        moving |= self.nav.tick(seconds);
        if self.slide_from.is_some() {
            if self.slide.tick(seconds) {
                moving = true;
            } else {
                self.slide_from = None;
            }
        }
        moving |= self.switch.tick(seconds);
        // El alto sigue a las semanas del mes que se ve.
        let open = if self.switch.is_on() {
            self.calendar_height()
        } else {
            0.0
        };
        self.inline.set_target(open);
        moving |= self.inline.tick(seconds);
        moving |= self.drawer.tick(seconds);
        self.below.set_target(self.below_target());
        moving |= self.below.tick(seconds);
        for wheel in self.all_wheels() {
            moving |= !wheel.is_empty() && wheel.tick(seconds);
        }
        if self.month_open {
            let [month, year] = &self.month_wheels;
            self.shown = (FIRST_YEAR + year.index() as u16, month.index() as u16 + 1);
        }
        moving
    }
}

//! Abrir, cerrar, resaltar y elegir.

use dokka_dropdown_menu::{
    DropdownDrop, DropdownRow, DropdownStyle, dropdown_menu, dropdown_menu_bounds,
    dropdown_menu_hit, dropdown_menu_next, dropdown_menu_size,
};
use dokka_liquid::Unfold;
use dokka_scene::Rect;
use dokka_web_canvas::{Input, Response, contains, paint_wallpaper, site_is_dark};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{compact, morph, paint, rows};

const BUTTON_WIDTH: f32 = 132.0;
const BUTTON_HEIGHT: f32 = 40.0;
/// Lo que hay que arrastrar desde el botón para elegir al soltar.
const DRAG: f32 = 8.0;

pub(crate) struct MenuDemo {
    style: DropdownStyle,
    /// La apertura de cada estilo.
    unfold: Unfold,
    drop: DropdownDrop,
    /// Por dónde va el resaltado del compacto, que se desliza.
    plate: Option<f32>,
    /// Lo que cede el compacto al pulsarlo: escala y desplazamiento.
    flex: (f32, f32, f32),
    /// Dónde se pulsó con el menú abierto, mientras no se suelte.
    pushed_from: Option<(f32, f32)>,
    highlighted: Option<usize>,
    over_button: bool,
    /// Dónde se pulsó el botón, mientras no se suelte.
    held_from: Option<(f32, f32)>,
    last_frame: Option<f64>,
}

fn screen(size: (f32, f32)) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: size.0,
        height: size.1,
    }
}

fn trigger(style: DropdownStyle, size: (f32, f32)) -> Rect {
    let width = match style {
        DropdownStyle::Actions => BUTTON_WIDTH,
        DropdownStyle::Compact => BUTTON_HEIGHT,
    };
    Rect {
        x: (size.0 - width) / 2.0,
        y: (size.1 - BUTTON_HEIGHT) / 2.0,
        width,
        height: BUTTON_HEIGHT,
    }
}

fn bounds(style: DropdownStyle, size: (f32, f32), rows: &[DropdownRow]) -> Rect {
    dropdown_menu_bounds(style, trigger(style, size), rows, screen(size))
}

const REDRAW: Response = Response {
    redraw: true,
    pointer: false,
};

impl MenuDemo {
    pub(crate) fn new() -> Self {
        Self {
            style: DropdownStyle::default(),
            unfold: Unfold::default(),
            drop: DropdownDrop::default(),
            plate: None,
            flex: (1.0, 0.0, 0.0),
            pushed_from: None,
            highlighted: None,
            over_button: false,
            held_from: None,
            last_frame: None,
        }
    }

    /// Cambia de estilo con el menú cerrado.
    pub(crate) fn restyle(&mut self, style: DropdownStyle) {
        self.style = style;
        self.unfold = Unfold::default();
        self.drop = DropdownDrop::default();
        (self.highlighted, self.held_from) = (None, None);
        (self.plate, self.pushed_from) = (None, None);
        self.flex = (1.0, 0.0, 0.0);
    }

    fn open(&mut self, open: bool) {
        match self.style {
            DropdownStyle::Actions => self.unfold.set(open),
            DropdownStyle::Compact => self.drop.set(open),
        }
        self.highlighted = None;
        (self.plate, self.pushed_from) = (None, None);
    }

    fn is_open(&self) -> bool {
        self.unfold.is_open() || self.drop.is_open()
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        let theme = paint::theme(dark);
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let style = self.style;
        let button = trigger(style, size);
        let whole = || paint::button(ctx, &theme, style, button, self.over_button);
        // Cuando se abre, el botón ya es el menú: no se dibuja aparte.
        if !self.unfold.is_visible() && !self.drop.is_visible() {
            return whole();
        }
        let rows = rows::menu();
        let area = bounds(style, size, &rows);
        let mut menu = dropdown_menu(&theme, style, area, &rows, self.highlighted);
        let face = || paint::face(ctx, &theme, style, button);
        if style == DropdownStyle::Actions {
            if self.unfold.progress() != 1.0 {
                return morph::paint(ctx, &self.unfold, button, face, menu);
            }
            return paint::glass(ctx, menu);
        }
        if !self.drop.is_settled() {
            let frame = self.drop.frame(button, area);
            return compact::paint(ctx, &frame, button, menu, &paint::SHADOW, whole, face);
        }
        if let (Some(plate), Some(y)) = (menu.highlight.as_mut(), self.plate) {
            plate.bounds.y = area.y + y;
        }
        ctx.save();
        let painted = compact::flex(ctx, button, self.flex).and_then(|()| paint::glass(ctx, menu));
        ctx.restore();
        painted
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let rows = rows::menu();
        let style = self.style;
        let menu = bounds(style, size, &rows);
        let button = trigger(style, size);
        match input {
            Input::Move { x, y } => {
                let open = self.is_open();
                if let Some((from_x, from_y)) = self.pushed_from {
                    let dx = compact::resistance(x - from_x);
                    let dy = compact::resistance(y - from_y);
                    (self.flex.1, self.flex.2) = (dx, dy);
                }
                self.over_button = !open && contains(&button, x, y);
                self.highlighted = open
                    .then(|| dropdown_menu_hit(style, &rows, menu, x, y))
                    .flatten();
                Response {
                    redraw: true,
                    pointer: self.over_button || self.highlighted.is_some(),
                }
            }
            Input::Down { x, y } => {
                if !self.is_open() {
                    if contains(&button, x, y) {
                        self.held_from = Some((x, y));
                        self.open(true);
                    }
                } else if !contains(&menu, x, y) {
                    self.open(false);
                } else {
                    // Se elige al soltar.
                    self.highlighted = dropdown_menu_hit(style, &rows, menu, x, y);
                    if style == DropdownStyle::Compact {
                        self.pushed_from = Some((x, y));
                    }
                }
                REDRAW
            }
            Input::Up { x, y } => {
                // Desde el botón, solo cuenta si se arrastró hasta la acción.
                let click_on_button = self
                    .held_from
                    .take()
                    .is_some_and(|(from_x, from_y)| (x - from_x).hypot(y - from_y) <= DRAG);
                self.pushed_from = None;
                let over = dropdown_menu_hit(style, &rows, menu, x, y);
                if self.is_open() && !click_on_button && over.is_some() {
                    self.open(false);
                }
                REDRAW
            }
            Input::Leave => {
                (self.over_button, self.held_from, self.pushed_from) = (false, None, None);
                REDRAW
            }
            Input::Key { key } => self.key(&key),
            _ => Response::default(),
        }
    }

    fn key(&mut self, key: &str) -> Response {
        let rows = rows::menu();
        if !self.is_open() {
            if !matches!(key, "Enter" | " " | "ArrowDown") {
                return Response::default();
            }
            self.open(true);
            self.highlighted = dropdown_menu_next(&rows, None, true);
            return REDRAW;
        }
        match key {
            "ArrowDown" | "ArrowUp" => {
                let down = key == "ArrowDown";
                self.highlighted = dropdown_menu_next(&rows, self.highlighted, down);
            }
            "Enter" | " " | "Escape" => self.open(false),
            _ => return Response::default(),
        }
        REDRAW
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let unfolding = self.unfold.tick(seconds);
        let dropping = self.drop.tick(seconds);
        let moving = self.glide_plate(seconds) | self.settle_flex(seconds);
        unfolding || dropping || moving
    }

    /// El resaltado del compacto se desliza hasta la fila.
    fn glide_plate(&mut self, seconds: f32) -> bool {
        if self.style != DropdownStyle::Compact {
            return false;
        }
        let Some(index) = self.highlighted else {
            self.plate = None;
            return false;
        };
        // La fila resaltada, medida desde la esquina del menú.
        let rows = rows::menu();
        let size = dropdown_menu_size(self.style, &rows);
        let area = Rect {
            x: 0.0,
            y: 0.0,
            width: size.width,
            height: size.height,
        };
        let theme = paint::theme(false);
        let Some(row) = dropdown_menu(&theme, self.style, area, &rows, Some(index)).highlight
        else {
            return false;
        };
        let top = row.bounds.y;
        let from = self.plate.unwrap_or(top);
        let next = from + (top - from) * (1.0 - (-seconds / 0.025).exp());
        self.plate = Some(if (top - next).abs() < 0.2 { top } else { next });
        self.plate != Some(from)
    }

    fn settle_flex(&mut self, seconds: f32) -> bool {
        let pushed = self.pushed_from.is_some();
        let grow = if pushed { 1.025 } else { 1.0 };
        let ease = 1.0 - (-seconds / 0.04).exp();
        let before = self.flex;
        let toward = |from: f32, to: f32| {
            let next = from + (to - from) * ease;
            if (to - next).abs() < 0.001 { to } else { next }
        };
        self.flex.0 = toward(self.flex.0, grow);
        if !pushed {
            self.flex.1 = toward(self.flex.1, 0.0);
            self.flex.2 = toward(self.flex.2, 0.0);
        }
        self.flex != before
    }
}

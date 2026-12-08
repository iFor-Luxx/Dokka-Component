//! Los tres valores y qué les hace el ratón y el teclado.

use dokka_scene::Rect;
use dokka_stepper::{
    Liquid, StepperHold, StepperSide, StepperStyle, stepper_hit, stepper_size, stepper_step,
};
use dokka_text_field::TextEdit;
use dokka_web_canvas::{Input, Response, contains};

pub(crate) struct Item {
    pub label: &'static str,
    pub unit: &'static str,
    pub value: i64,
    range: (i64, i64),
    pub edit: TextEdit,
    pub liquid: Liquid,
}

impl Item {
    fn new(label: &'static str, unit: &'static str, value: i64, range: (i64, i64)) -> Self {
        Self {
            label,
            unit,
            value,
            range,
            edit: TextEdit::new(value.to_string()),
            liquid: Liquid::default(),
        }
    }

    pub(crate) fn at(&self) -> (bool, bool) {
        (self.value >= self.range.1, self.value <= self.range.0)
    }

    fn set(&mut self, value: i64) {
        self.value = value.clamp(self.range.0, self.range.1);
        self.edit = TextEdit::new(self.value.to_string());
    }

    fn step(&mut self, side: StepperSide) {
        self.set(stepper_step(self.value, side, 1, self.range));
    }

    /// Lo escrito pasa a ser el valor.
    fn commit(&mut self) {
        let typed = self.edit.text().parse().unwrap_or(self.value);
        self.set(typed);
    }
}

pub(crate) struct StepperDemo {
    pub style: StepperStyle,
    pub items: [Item; 3],
    pub focused: Option<usize>,
    /// Se está escribiendo en el campo del que tiene el foco.
    pub typing: bool,
    pub hold: StepperHold,
    /// Lo último fue el teclado.
    pub by_key: bool,
    last_frame: Option<f64>,
}

/// Dónde va cada cosa dentro de la ventana.
pub(crate) struct Layout {
    pub window: Rect,
}

const WIDTH: f32 = 420.0;
const ROW: f32 = 52.0;
pub(crate) const FIELD: (f32, f32) = (76.0, 28.0);

impl Layout {
    pub(crate) fn of(size: (f32, f32)) -> Self {
        let width = WIDTH.min(size.0 - 24.0);
        let height = 62.0 + ROW * 3.0 + 32.0;
        Self {
            window: Rect {
                x: ((size.0 - width) / 2.0).round(),
                y: ((size.1 - height) / 2.0).round(),
                width,
                height,
            },
        }
    }

    pub(crate) fn middle(&self, row: usize) -> f32 {
        self.window.y + 62.0 + 8.0 + ROW * row as f32 + ROW / 2.0
    }

    /// Dónde empiezan los controles: a la derecha de las etiquetas.
    pub(crate) fn column(&self) -> f32 {
        self.window.x + self.window.width / 2.0
    }

    pub(crate) fn field(&self, row: usize) -> Rect {
        Rect {
            x: self.column(),
            y: self.middle(row) - FIELD.1 / 2.0,
            width: FIELD.0,
            height: FIELD.1,
        }
    }

    pub(crate) fn control(&self, style: StepperStyle, row: usize) -> Rect {
        let (width, height) = stepper_size(style);
        let after = match style {
            StepperStyle::Vertical => FIELD.0 + 8.0,
            StepperStyle::Horizontal => 70.0,
        };
        Rect {
            x: self.column() + after,
            y: self.middle(row) - height / 2.0,
            width,
            height,
        }
    }
}

impl StepperDemo {
    pub(crate) fn new() -> Self {
        Self {
            style: StepperStyle::default(),
            items: [
                Item::new("Copias:", "", 1, (1, 99)),
                Item::new("Tamaño de letra:", "pt", 12, (8, 96)),
                Item::new("Margen:", "mm", 15, (0, 50)),
            ],
            focused: Some(0),
            typing: false,
            hold: StepperHold::default(),
            by_key: false,
            last_frame: None,
        }
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        let style = match id {
            "mac" => StepperStyle::Vertical,
            "horizontal" => StepperStyle::Horizontal,
            _ => return false,
        };
        *self = Self {
            style,
            ..Self::new()
        };
        true
    }

    fn control_at(&self, layout: &Layout, x: f32, y: f32) -> Option<(usize, StepperSide)> {
        (0..self.items.len()).find_map(|row| {
            stepper_hit(self.style, layout.control(self.style, row), x, y).map(|side| (row, side))
        })
    }

    fn field_at(&self, layout: &Layout, x: f32, y: f32) -> Option<usize> {
        if self.style != StepperStyle::Vertical {
            return None;
        }
        (0..self.items.len()).find(|row| contains(&layout.field(*row), x, y))
    }

    fn commit(&mut self) {
        if self.typing
            && let Some(item) = self.focused.and_then(|row| self.items.get_mut(row))
        {
            item.commit();
        }
        self.typing = false;
    }

    fn release(&mut self, x: f32, y: f32, layout: &Layout) {
        self.hold.release();
        for (row, item) in self.items.iter_mut().enumerate() {
            item.liquid.release(layout.control(self.style, row), x, y);
        }
    }

    fn key(&mut self, key: &str) -> bool {
        // Con Shift solo se selecciona texto: no hay atajos para el valor.
        let extend = key.starts_with("Shift+");
        let name = key.trim_start_matches("Shift+");
        let typing = self.typing;
        self.by_key = true;
        let Some(item) = self.focused.and_then(|row| self.items.get_mut(row)) else {
            return false;
        };
        match name {
            "ArrowUp" | "ArrowDown" => {
                let side = if name == "ArrowUp" {
                    StepperSide::Increase
                } else {
                    StepperSide::Decrease
                };
                if typing {
                    item.commit();
                }
                item.step(side);
                if typing {
                    item.edit.select_all();
                }
            }
            "Enter" if typing => {
                item.commit();
                self.typing = false;
            }
            "Escape" => {
                item.set(item.value);
                self.typing = false;
            }
            "Backspace" if typing => item.edit.backspace(),
            "Delete" if typing => item.edit.delete(),
            "ArrowLeft" if typing => item.edit.left(extend),
            "ArrowRight" if typing => item.edit.right(extend),
            _ if typing && name.chars().all(|c| c.is_ascii_digit()) && name.len() == 1 => {
                if item.edit.text().len() < 3 || item.edit.selection().is_some() {
                    item.edit.insert(name);
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let layout = Layout::of(size);
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                let over = self.control_at(&layout, x, y).map(|(row, _)| row);
                pointer = over.is_some();
                let mut changed = false;
                for (row, item) in self.items.iter_mut().enumerate() {
                    let before = item.liquid;
                    item.liquid.hover(over == Some(row));
                    item.liquid.drag(x, y);
                    changed |= before != item.liquid;
                }
                changed
            }
            Input::Down { x, y } => {
                self.commit();
                self.by_key = false;
                if let Some((row, side)) = self.control_at(&layout, x, y) {
                    self.focused = Some(row);
                    self.hold.press(side);
                    if let Some(item) = self.items.get_mut(row) {
                        item.liquid.press(x, y);
                        item.step(side);
                    }
                } else if let Some(row) = self.field_at(&layout, x, y) {
                    self.focused = Some(row);
                    self.typing = true;
                    if let Some(item) = self.items.get_mut(row) {
                        item.edit.select_all();
                    }
                } else {
                    self.focused = None;
                }
                true
            }
            Input::Up { x, y } => {
                self.release(x, y, &layout);
                true
            }
            Input::Leave => {
                self.release(-1.0, -1.0, &layout);
                for item in &mut self.items {
                    item.liquid.hover(false);
                }
                true
            }
            Input::Key { key } => self.key(&key),
            Input::Wheel { .. } => false,
        };
        Response { redraw, pointer }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let steps = self.hold.tick(seconds);
        if let (Some(side), Some(row)) = (self.hold.side(), self.focused)
            && let Some(item) = self.items.get_mut(row)
        {
            for _ in 0..steps {
                item.step(side);
            }
        }
        let mut moving = self.hold.side().is_some();
        for item in &mut self.items {
            moving |= item.liquid.tick(seconds);
        }
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

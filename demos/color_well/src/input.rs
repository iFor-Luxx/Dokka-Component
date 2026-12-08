//! Ratón y teclado.

use dokka_color_well::{
    ColorValue, PickerHit, PickerTab, pencil_color, picker_drag, picker_hit, swatch_color,
    swatch_popover, swatch_step,
};
use dokka_scene::{Color, Size};
use dokka_text_field::TextEdit;
use dokka_web_canvas::{Input, Response, contains};

use crate::state::{Carry, Open, WellDemo};

/// Lo que se mueve antes de que un clic pase a ser un arrastre.
const SLACK: f32 = 4.0;

impl WellDemo {
    /// El color nuevo de la casilla, conservando su opacidad.
    fn paint_well(&mut self, index: usize, color: Color) {
        self.set(index, ColorValue::from_color(color));
    }

    fn swatches(&self, index: usize, size: (f32, f32)) -> Option<dokka_color_well::SwatchPopover> {
        let layout = self.layout(size);
        let anchor = *layout.wells.get(index)?;
        let screen = Size {
            width: size.0,
            height: size.1,
        };
        let chosen = self.values.get(index)?.to_color();
        Some(swatch_popover(
            &dokka_theme::light(),
            anchor,
            screen,
            chosen,
        ))
    }

    fn picker_at(&self, size: (f32, f32), x: f32, y: f32) -> Option<PickerHit> {
        matches!(self.open, Open::Picker(_))
            .then(|| picker_hit(self.layout(size).picker, self.tab, x, y))
            .flatten()
    }

    fn press(&mut self, x: f32, y: f32, size: (f32, f32)) -> bool {
        if self.picking.is_some() {
            if let Some(color) = self.sampled {
                self.paint_well(self.editing, color);
            }
            self.picking = None;
            return true;
        }
        let layout = self.layout(size);
        if let Open::Swatches(index) = self.open
            && let Some(parts) = self.swatches(index, size)
            && contains(&parts.popover.bounds, x, y)
        {
            if contains(&parts.more, x, y) {
                self.show(Open::Picker(index));
            } else if let Some(cell) = parts.cells.iter().position(|c| contains(c, x, y)) {
                self.paint_well(index, swatch_color(cell));
                self.show(Open::Nothing);
            }
            return true;
        }
        if let Some(index) = layout.wells.iter().position(|w| contains(w, x, y)) {
            let color = self
                .values
                .get(index)
                .map_or_else(|| Color::rgba(0, 0, 0, 255), |value| value.to_color());
            self.carry = Some(Carry {
                color,
                well: Some(index),
                start: (x, y),
                at: (x, y),
                moved: false,
            });
            return true;
        }
        if matches!(self.open, Open::Picker(_)) && contains(&layout.panel, x, y) {
            self.press_picker(x, y, size);
            return true;
        }
        let was = self.open != Open::Nothing;
        self.show(Open::Nothing);
        was
    }

    fn press_picker(&mut self, x: f32, y: f32, size: (f32, f32)) {
        let layout = self.layout(size);
        // El botón rojo de la ventana.
        if x < layout.panel.x + 34.0 && y < layout.panel.y + 30.0 {
            self.show(Open::Nothing);
            return;
        }
        let hit = self.picker_at(size, x, y);
        if hit != Some(PickerHit::Hex) {
            self.commit();
        }
        let current = self.current();
        let carry = |color| Carry {
            color,
            well: None,
            start: (x, y),
            at: (x, y),
            moved: false,
        };
        match hit {
            Some(PickerHit::Tab(tab)) => self.tab = tab,
            Some(PickerHit::Pencil(index)) => {
                self.set(
                    self.editing,
                    ColorValue {
                        alpha: current.alpha,
                        ..ColorValue::from_color(pencil_color(index))
                    },
                );
            }
            Some(PickerHit::Hex) => {
                let mut edit = TextEdit::new(current.hex());
                edit.select_all();
                self.typing = Some(edit);
            }
            Some(PickerHit::Current) => self.carry = Some(carry(current.to_color())),
            Some(PickerHit::Slot(index)) => {
                self.carry = self.saved.get(index).copied().flatten().map(carry);
            }
            Some(PickerHit::Eyedropper) => {
                self.picking = Some((x, y));
                self.sampled = None;
            }
            Some(hit) => {
                self.dragging = Some(hit);
                if let Some(value) = picker_drag(layout.picker, hit, current, x, y) {
                    self.set(self.editing, value);
                }
            }
            None => {}
        }
    }

    fn release(&mut self, x: f32, y: f32, size: (f32, f32)) -> bool {
        let dragged = self.dragging.take().is_some();
        let Some(carry) = self.carry.take() else {
            return dragged;
        };
        let layout = self.layout(size);
        let well = layout.wells.iter().position(|w| contains(w, x, y));
        if !carry.moved {
            // Un clic: la casilla abre; un color guardado se aplica.
            match carry.well {
                Some(index) => {
                    let next = if self.full {
                        Open::Picker(index)
                    } else {
                        Open::Swatches(index)
                    };
                    let again = self.open == next;
                    self.show(if again { Open::Nothing } else { next });
                }
                None => {
                    if let Some(PickerHit::Slot(_)) = self.picker_at(size, x, y) {
                        self.paint_well(self.editing, carry.color);
                    }
                }
            }
        } else if let Some(index) = well {
            self.paint_well(index, carry.color);
        } else if let Some(PickerHit::Slot(index)) = self.picker_at(size, x, y)
            && let Some(slot) = self.saved.get_mut(index)
        {
            *slot = Some(carry.color);
        }
        true
    }

    fn key(&mut self, key: &str, size: (f32, f32)) -> bool {
        if self.typing.is_some() {
            let extend = key.starts_with("Shift+");
            match key.trim_start_matches("Shift+") {
                "Enter" => self.commit(),
                "Escape" => self.typing = None,
                name => {
                    let Some(edit) = self.typing.as_mut() else {
                        return false;
                    };
                    match name {
                        "Backspace" => edit.backspace(),
                        "Delete" => edit.delete(),
                        "ArrowLeft" => edit.left(extend),
                        "ArrowRight" => edit.right(extend),
                        "Ctrl+a" => edit.select_all(),
                        c if c.chars().all(|c| c.is_ascii_hexdigit()) && c.len() == 1 => {
                            if edit.text().len() < 6 || edit.selection().is_some() {
                                edit.insert(c);
                            }
                        }
                        _ => return false,
                    }
                }
            }
            return true;
        }
        if key == "Escape" {
            if self.picking.take().is_none() {
                self.show(Open::Nothing);
            }
            return true;
        }
        let Open::Swatches(index) = self.open else {
            return false;
        };
        let step = match key {
            "ArrowLeft" => (-1, 0),
            "ArrowRight" => (1, 0),
            "ArrowUp" => (0, -1),
            "ArrowDown" => (0, 1),
            "Enter" => {
                self.show(Open::Nothing);
                return true;
            }
            _ => return false,
        };
        let Some(parts) = self.swatches(index, size) else {
            return false;
        };
        let now = self.values.get(index).map(|value| value.to_color());
        let at = (0..parts.cells.len())
            .find(|cell| Some(swatch_color(*cell)) == now)
            .map_or(0, |cell| swatch_step(cell, step.0, step.1));
        self.paint_well(index, swatch_color(at));
        true
    }

    fn pointer_over(&self, x: f32, y: f32, size: (f32, f32)) -> bool {
        let layout = self.layout(size);
        let swatch = match self.open {
            Open::Swatches(index) => self.swatches(index, size).is_some_and(|parts| {
                contains(&parts.more, x, y) || parts.cells.iter().any(|c| contains(c, x, y))
            }),
            _ => false,
        };
        swatch
            || layout.wells.iter().any(|w| contains(w, x, y))
            || self.picker_at(size, x, y).is_some()
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                pointer = self.pointer_over(x, y, size);
                let layout = self.layout(size);
                let hovered = layout.wells.iter().position(|w| contains(w, x, y));
                let mut changed = hovered != self.hovered;
                self.hovered = hovered;
                if self.picking.is_some() {
                    self.picking = Some((x, y));
                    changed = true;
                }
                if let Some(carry) = self.carry.as_mut() {
                    carry.at = (x, y);
                    carry.moved |= (x - carry.start.0).hypot(y - carry.start.1) > SLACK;
                    changed = true;
                }
                if let Some(hit) = self.dragging
                    && let Some(value) = picker_drag(layout.picker, hit, self.current(), x, y)
                {
                    self.set(self.editing, value);
                    changed = true;
                }
                changed
            }
            Input::Down { x, y } => self.press(x, y, size),
            Input::Up { x, y } => self.release(x, y, size),
            Input::Leave => {
                self.hovered = None;
                self.dragging = None;
                self.carry = None;
                true
            }
            Input::Key { key } => self.key(&key, size),
            Input::Wheel { .. } => false,
        };
        // La casilla del código solo existe en su pestaña.
        if self.tab != PickerTab::Sliders {
            self.typing = None;
        }
        Response { redraw, pointer }
    }
}

//! Lo que se está editando y dónde está cada cosa.

use std::sync::Arc;

use dokka_color_well::{
    ColorValue, PICKER_HEIGHT, PICKER_WIDTH, PickerHit, PickerTab, WELL_HEIGHT, WELL_WIDTH,
    color_wheel,
};
use dokka_liquid::Glide;
use dokka_scene::{Bitmap, Color, Rect};
use dokka_text_field::TextEdit;

const MAIN: (f32, f32) = (300.0, 316.0);
const BAR: f32 = 40.0;
const GAP: f32 = 16.0;
/// `Glide` se detiene cerca de su meta: va de 0 a este valor.
pub(crate) const FULL: f32 = 100.0;

pub(crate) const NAMES: [&str; 2] = ["Fondo", "Texto"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Open {
    Nothing,
    Swatches(usize),
    Picker(usize),
}

/// Un color que se está llevando de un sitio a otro.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Carry {
    pub color: Color,
    /// La casilla de la que salió, si salió de una.
    pub well: Option<usize>,
    pub start: (f32, f32),
    pub at: (f32, f32),
    pub moved: bool,
}

pub(crate) struct WellDemo {
    /// El globo de muestras o el selector completo.
    pub full: bool,
    pub values: [ColorValue; 2],
    pub open: Open,
    /// La casilla que manda en el selector, aunque se esté cerrando.
    pub editing: usize,
    /// Cuánto ha salido el selector.
    pub shown: Glide,
    pub tab: PickerTab,
    pub saved: [Option<Color>; 30],
    pub dragging: Option<PickerHit>,
    pub carry: Option<Carry>,
    pub hovered: Option<usize>,
    /// El cuentagotas: dónde está el cursor y qué color hay debajo.
    pub picking: Option<(f32, f32)>,
    pub sampled: Option<Color>,
    pub typing: Option<TextEdit>,
    wheel: (u8, Arc<Bitmap>),
    last_frame: Option<f64>,
}

fn value(red: u8, green: u8, blue: u8) -> ColorValue {
    ColorValue::from_color(Color::rgba(red, green, blue, 255))
}

impl Default for WellDemo {
    fn default() -> Self {
        let mut saved = [None; 30];
        let first = [(10, 132, 255), (52, 199, 89), (255, 159, 10), (255, 69, 58)];
        for (slot, (r, g, b)) in saved.iter_mut().zip(first) {
            *slot = Some(Color::rgba(r, g, b, 255));
        }
        Self {
            full: false,
            values: [value(255, 236, 204), value(92, 56, 24)],
            open: Open::Nothing,
            editing: 0,
            shown: Glide::at(0.0),
            tab: PickerTab::Wheel,
            saved,
            dragging: None,
            carry: None,
            hovered: None,
            picking: None,
            sampled: None,
            typing: None,
            wheel: (255, color_wheel(340, 1.0)),
            last_frame: None,
        }
    }
}

/// Las dos ventanas; la principal se corre a la izquierda para dejar sitio.
pub(crate) struct Layout {
    pub main: Rect,
    pub card: Rect,
    pub wells: [Rect; 2],
    pub panel: Rect,
    /// El contenido del selector, bajo su barra de título.
    pub picker: Rect,
}

impl WellDemo {
    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        let full = match id {
            "muestras" => false,
            "selector" => true,
            _ => return false,
        };
        *self = Self {
            full,
            ..Self::default()
        };
        if full {
            self.open = Open::Picker(0);
            self.shown = Glide::at(FULL);
        }
        true
    }

    pub(crate) fn progress(&self) -> f32 {
        (self.shown.value() / FULL).clamp(0.0, 1.0)
    }

    pub(crate) fn layout(&self, size: (f32, f32)) -> Layout {
        let progress = self.progress();
        // Con muestras se deja sitio al globo, para que no tape la tarjeta.
        let globe = if self.full { 0.0 } else { 280.0 };
        let alone = ((size.0 - MAIN.0 - globe) / 2.0).max(8.0);
        let paired = ((size.0 - MAIN.0 - GAP - PICKER_WIDTH) / 2.0).max(8.0);
        let main = Rect {
            x: (alone + (paired - alone) * progress).round(),
            y: ((size.1 - MAIN.1) / 2.0).round(),
            width: MAIN.0,
            height: MAIN.1,
        };
        let height = PICKER_HEIGHT + BAR + 10.0;
        let panel = Rect {
            x: (paired + MAIN.0 + GAP)
                .min(size.0 - PICKER_WIDTH - 8.0)
                .round(),
            y: ((size.1 - height) / 2.0).round(),
            width: PICKER_WIDTH,
            height,
        };
        let well = |row: f32| Rect {
            x: main.x + main.width - 24.0 - WELL_WIDTH,
            y: main.y + 218.0 + 40.0 * row,
            width: WELL_WIDTH,
            height: WELL_HEIGHT,
        };
        Layout {
            main,
            card: Rect {
                x: main.x + 20.0,
                y: main.y + 52.0,
                width: main.width - 40.0,
                height: 146.0,
            },
            wells: [well(0.0), well(1.0)],
            panel,
            picker: Rect {
                y: panel.y + BAR,
                ..panel
            },
        }
    }

    pub(crate) fn show(&mut self, open: Open) {
        self.commit();
        self.open = open;
        self.picking = None;
        self.dragging = None;
        if let Open::Picker(index) | Open::Swatches(index) = open {
            self.editing = index;
        }
        let target = if matches!(open, Open::Picker(_)) {
            FULL
        } else {
            0.0
        };
        self.shown.set_target(target);
    }

    pub(crate) fn current(&self) -> ColorValue {
        self.values.get(self.editing).copied().unwrap_or_default()
    }

    pub(crate) fn set(&mut self, index: usize, value: ColorValue) {
        if let Some(slot) = self.values.get_mut(index) {
            *slot = value;
        }
    }

    /// Da por escrito lo que haya en la casilla del código.
    pub(crate) fn commit(&mut self) {
        if let Some(edit) = self.typing.take()
            && let Some(value) = self.current().with_hex(edit.text())
        {
            self.set(self.editing, value);
        }
    }

    /// La rueda con el brillo actual; solo se rehace cuando cambia.
    pub(crate) fn wheel(&mut self) -> Arc<Bitmap> {
        let level = (self.current().brightness * 255.0).round() as u8;
        if level != self.wheel.0 {
            self.wheel = (level, color_wheel(340, f32::from(level) / 255.0));
        }
        Arc::clone(&self.wheel.1)
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let target = if matches!(self.open, Open::Picker(_)) {
            FULL
        } else {
            0.0
        };
        let pending = self.shown.value() != target;
        let moving = self.shown.tick(seconds) || pending;
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

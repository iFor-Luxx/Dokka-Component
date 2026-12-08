//! Las tres casillas y qué les hace el ratón y el teclado.

use dokka_combo_box::{
    COMBO_HEIGHT, ComboHit, TextEdit, combo_complete, combo_hit, combo_list_hit, combo_matches,
    combo_scroll,
};
use dokka_liquid::Glide;
use dokka_scene::Rect;
use dokka_web_canvas::{Input, Response};

const CITIES: &[&str] = &[
    "Barcelona",
    "Bogotá",
    "Buenos Aires",
    "Ciudad de México",
    "Córdoba",
    "Lima",
    "Madrid",
    "Montevideo",
    "Quito",
    "Santiago",
    "Sevilla",
    "Valencia",
];
const FONTS: &[&str] = &[
    "Arial",
    "Calibri",
    "Cambria",
    "Consolas",
    "Courier New",
    "Georgia",
    "Segoe UI",
    "Times New Roman",
    "Verdana",
];
const SIZES: &[&str] = &["10", "12", "14", "16", "18", "24", "32"];

/// `Glide` se detiene cerca de su meta: va de 0 a este valor.
const FULL: f32 = 100.0;
const WINDOW: (f32, f32) = (420.0, 380.0);

pub(crate) struct Item {
    pub label: &'static str,
    pub options: &'static [&'static str],
    pub edit: TextEdit,
    /// Lo último que se dio por bueno.
    pub value: String,
}

impl Item {
    fn new(label: &'static str, options: &'static [&'static str], value: &str) -> Self {
        Self {
            label,
            options,
            edit: TextEdit::new(value),
            value: value.to_owned(),
        }
    }

    /// Da por bueno lo escrito; vacío, vuelve a lo de antes.
    fn commit(&mut self) {
        let typed = self.edit.text().trim();
        if !typed.is_empty() {
            self.value = typed.to_owned();
        }
        self.edit = TextEdit::new(self.value.clone());
    }
}

pub(crate) struct ComboDemo {
    pub completes: bool,
    pub items: [Item; 3],
    pub focus: Option<usize>,
    pub open: bool,
    /// Las opciones que enseña la lista.
    pub shown: Vec<usize>,
    pub highlighted: Option<usize>,
    pub scroll: usize,
    pub unfold: Glide,
    last_frame: Option<f64>,
}

impl Default for ComboDemo {
    fn default() -> Self {
        Self {
            completes: false,
            items: [
                Item::new("Ciudad:", CITIES, "Madrid"),
                Item::new("Fuente:", FONTS, "Georgia"),
                Item::new("Tamaño:", SIZES, "18"),
            ],
            focus: None,
            open: false,
            shown: Vec::new(),
            highlighted: None,
            scroll: 0,
            unfold: Glide::at(0.0),
            last_frame: None,
        }
    }
}

pub(crate) struct Layout {
    pub window: Rect,
    pub fields: [Rect; 3],
    pub sample: Rect,
}

pub(crate) fn layout(size: (f32, f32)) -> Layout {
    let window = Rect {
        x: ((size.0 - WINDOW.0) / 2.0).round(),
        y: ((size.1 - WINDOW.1) / 2.0).round(),
        width: WINDOW.0,
        height: WINDOW.1,
    };
    let field = |row: f32| Rect {
        x: window.x + 130.0,
        y: window.y + 66.0 + 42.0 * row,
        width: 230.0,
        height: COMBO_HEIGHT,
    };
    Layout {
        window,
        fields: [field(0.0), field(1.0), field(2.0)],
        sample: Rect {
            x: window.x + 20.0,
            y: window.y + 206.0,
            width: window.width - 40.0,
            height: 150.0,
        },
    }
}

impl ComboDemo {
    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        let completes = match id {
            "lista" => false,
            "autocompletar" => true,
            _ => return false,
        };
        *self = Self {
            completes,
            ..Self::default()
        };
        true
    }

    /// Vuelve a calcular lo que enseña la lista de la casilla con el foco.
    fn refresh(&mut self, filter: bool) {
        let Some(item) = self.focus.and_then(|i| self.items.get(i)) else {
            return;
        };
        // Lo escrito de verdad es lo que hay antes de la parte completada.
        let typed: String = match item.edit.selection() {
            Some((from, _)) => item.edit.text().chars().take(from).collect(),
            None => item.edit.text().to_owned(),
        };
        self.shown = if filter {
            combo_matches(item.options, &typed)
        } else {
            (0..item.options.len()).collect()
        };
        let text = item.edit.text().to_lowercase();
        self.highlighted = self.shown.iter().position(|&i| {
            item.options
                .get(i)
                .is_some_and(|option| option.to_lowercase() == text)
        });
        let at = self.highlighted.unwrap_or(0);
        self.scroll = combo_scroll(at, self.scroll, self.shown.len());
    }

    fn set_open(&mut self, open: bool) {
        self.open = open;
        if open {
            self.unfold = Glide::at(0.0);
            self.unfold.set_target(FULL);
        }
    }

    fn focus_on(&mut self, index: Option<usize>) {
        if self.focus != index {
            if let Some(item) = self.focus.and_then(|i| self.items.get_mut(i)) {
                item.commit();
            }
            self.focus = index;
            self.open = false;
            self.scroll = 0;
            if let Some(item) = index.and_then(|i| self.items.get_mut(i)) {
                item.edit.select_all();
            }
        }
    }

    /// Pone en la casilla la opción de la fila `at` de la lista.
    fn choose(&mut self, at: usize) {
        let option = self.shown.get(at).copied();
        if let Some(item) = self.focus.and_then(|i| self.items.get_mut(i))
            && let Some(text) = option.and_then(|i| item.options.get(i))
        {
            item.edit = TextEdit::new(*text);
            item.commit();
        }
        self.open = false;
    }

    fn move_highlight(&mut self, down: bool) {
        if !self.open {
            self.refresh(false);
            self.set_open(true);
            return;
        }
        let Some(last) = self.shown.len().checked_sub(1) else {
            return;
        };
        let at = match self.highlighted {
            None => 0,
            Some(at) if down => (at + 1).min(last),
            Some(at) => at.saturating_sub(1),
        };
        self.highlighted = Some(at);
        self.scroll = combo_scroll(at, self.scroll, self.shown.len());
    }

    fn key(&mut self, key: &str) -> bool {
        let Some(index) = self.focus else {
            return false;
        };
        let extend = key.starts_with("Shift+");
        let name = key.trim_start_matches("Shift+");
        match name {
            "ArrowDown" => self.move_highlight(true),
            "ArrowUp" => self.move_highlight(false),
            "Enter" => match self.highlighted.filter(|_| self.open) {
                Some(at) => self.choose(at),
                None => {
                    self.open = false;
                    if let Some(item) = self.items.get_mut(index) {
                        item.commit();
                    }
                }
            },
            "Escape" => {
                if self.open {
                    self.open = false;
                } else {
                    self.focus_on(None);
                }
            }
            _ => {
                let completes = self.completes;
                let Some(item) = self.items.get_mut(index) else {
                    return false;
                };
                let typed = match name {
                    "Backspace" => {
                        item.edit.backspace();
                        true
                    }
                    "Delete" => {
                        item.edit.delete();
                        true
                    }
                    "ArrowLeft" => {
                        item.edit.left(extend);
                        false
                    }
                    "ArrowRight" => {
                        item.edit.right(extend);
                        false
                    }
                    "Home" => {
                        item.edit.home(extend);
                        false
                    }
                    "End" => {
                        item.edit.end(extend);
                        false
                    }
                    "Ctrl+a" => {
                        item.edit.select_all();
                        false
                    }
                    letter if letter.chars().count() == 1 => {
                        let room = item.edit.text().chars().count() < 24;
                        if room || item.edit.selection().is_some() {
                            item.edit.insert(letter);
                            if completes {
                                combo_complete(item.options, &mut item.edit);
                            }
                        }
                        true
                    }
                    _ => return false,
                };
                if typed {
                    if completes {
                        self.refresh(true);
                        let any = !self.shown.is_empty();
                        if any && !self.open {
                            self.set_open(true);
                        }
                        self.open = any;
                    } else if self.open {
                        self.refresh(false);
                    }
                }
            }
        }
        true
    }

    fn row_at(&self, size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        let field = *layout(size).fields.get(self.focus?)?;
        self.open
            .then(|| combo_list_hit(field, self.shown.len(), self.scroll, x, y))
            .flatten()
    }

    fn field_at(size: (f32, f32), x: f32, y: f32) -> Option<(usize, ComboHit)> {
        layout(size)
            .fields
            .iter()
            .enumerate()
            .find_map(|(i, field)| Some((i, combo_hit(*field, x, y)?)))
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                let row = self.row_at(size, x, y);
                pointer = row.is_some()
                    || matches!(Self::field_at(size, x, y), Some((_, ComboHit::Button)));
                let changed = row.is_some() && row != self.highlighted;
                if changed {
                    self.highlighted = row;
                }
                changed
            }
            Input::Down { x, y } => {
                if let Some(row) = self.row_at(size, x, y) {
                    self.choose(row);
                } else if let Some((index, hit)) = Self::field_at(size, x, y) {
                    let was_open = self.open && self.focus == Some(index);
                    self.focus_on(Some(index));
                    match hit {
                        ComboHit::Button if was_open => self.open = false,
                        ComboHit::Button => {
                            self.refresh(false);
                            self.set_open(true);
                        }
                        ComboHit::Text => {
                            self.open = false;
                            if let Some(item) = self.items.get_mut(index) {
                                item.edit.select_all();
                            }
                        }
                    }
                } else {
                    self.focus_on(None);
                }
                true
            }
            Input::Wheel { delta, .. } => {
                let last = self.shown.len().saturating_sub(dokka_combo_box::COMBO_ROWS);
                let before = self.scroll;
                if self.open && delta != 0.0 {
                    self.scroll = if delta > 0.0 {
                        (self.scroll + 1).min(last)
                    } else {
                        self.scroll.saturating_sub(1)
                    };
                }
                before != self.scroll
            }
            Input::Key { key } => self.key(&key),
            _ => false,
        };
        Response { redraw, pointer }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let pending = self.open && self.unfold.value() != FULL;
        let moving = pending && (self.unfold.tick(seconds) || pending);
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    pub(crate) fn unfolded(&self) -> f32 {
        (self.unfold.value() / FULL).clamp(0.0, 1.0)
    }
}

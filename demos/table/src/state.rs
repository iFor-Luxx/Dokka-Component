//! Qué está elegido, ordenado y abierto, y qué pasa al pulsar.

use dokka_liquid::Glide;
use dokka_scene::Rect;
use dokka_table::{
    Accessory, GroupedParts, ListSection, TableColumn, TableHit, TableParts, TableRow, table_hit,
    table_resize, table_select, table_sort, table_step,
};
use dokka_tooltip::{Tip, tip_close};
use dokka_web_canvas::{Input, Response, contains};

use crate::data;

/// `Glide` se detiene cerca de su meta en unidades grandes.
pub(crate) const FULL: f32 = 100.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Case {
    #[default]
    Grouped,
    Columns,
    Tree,
}

pub(crate) struct TableDemo {
    pub case: Case,
    pub sections: Vec<ListSection>,
    pub rows: Vec<TableRow>,
    pub columns: Vec<TableColumn>,
    /// Ancho para el que se repartieron las columnas.
    pub fitted: f32,
    pub selected: Vec<usize>,
    anchor: Option<usize>,
    /// La fila desde la que siguen las flechas.
    cursor: Option<usize>,
    pub sort: (usize, bool),
    pub scroll: f32,
    /// La fila de la lista que se está pulsando o tiene el teclado.
    pub marked: Option<usize>,
    /// Línea que se arrastra y dónde iba el cursor.
    dragging: Option<(usize, f32)>,
    toggle: bool,
    range: bool,
    pub grouped: Option<GroupedParts>,
    pub table: Option<TableParts>,
    /// El botón de ayuda, donde se pintó.
    pub help: Option<Rect>,
    /// El consejo está abierto.
    pub offered: bool,
    pub shown: Glide,
    /// Dónde se pintó.
    pub tip: Option<Tip>,
    last_frame: Option<f64>,
}

impl TableDemo {
    pub(crate) fn new() -> Self {
        let mut demo = Self {
            case: Case::default(),
            sections: data::list(),
            rows: Vec::new(),
            columns: Vec::new(),
            fitted: 0.0,
            selected: Vec::new(),
            anchor: None,
            cursor: None,
            sort: (0, true),
            scroll: 0.0,
            marked: None,
            dragging: None,
            toggle: false,
            range: false,
            grouped: None,
            table: None,
            help: None,
            offered: false,
            shown: Glide::at(0.0),
            tip: None,
            last_frame: None,
        };
        demo.restart();
        demo
    }

    fn restart(&mut self) {
        self.sections = data::list();
        self.rows = match self.case {
            Case::Tree => data::tree(),
            _ => data::files(),
        };
        self.sort = (0, true);
        table_sort(&mut self.rows, 0, true);
        self.fitted = 0.0;
        self.selected = vec![if self.case == Case::Tree { 4 } else { 2 }];
        self.anchor = self.selected.first().copied();
        self.cursor = self.anchor;
        self.scroll = 0.0;
        self.marked = None;
        self.dragging = None;
        self.grouped = None;
        self.table = None;
        self.help = None;
        self.offered = false;
        self.shown = Glide::at(0.0);
        self.tip = None;
    }

    fn offer(&mut self) {
        self.offered = true;
        self.shown.set_target(FULL);
    }

    fn dismiss(&mut self) {
        self.offered = false;
        self.shown.set_target(0.0);
    }

    /// El consejo sale al acercarse al botón y se va al alejarse de él y de
    /// la tarjeta. Devuelve `true` si cambió.
    fn hover_help(&mut self, x: f32, y: f32) -> bool {
        let Some(button) = self.help else {
            return false;
        };
        let was = self.offered;
        if contains(&button, x, y) {
            self.offer();
        } else if let Some(tip) = self.tip.filter(|_| was) {
            // Con el hueco entre los dos, para poder llegar a la tarjeta.
            let bridge = Rect {
                y: button.y + button.height,
                height: tip.bounds.y - button.y - button.height,
                ..button
            };
            if !contains(&tip.bounds, x, y) && !contains(&bridge, x, y) {
                self.dismiss();
            }
        }
        was != self.offered
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let target = if self.offered { FULL } else { 0.0 };
        let pending = (self.shown.value() - target).abs() > 0.5;
        let moving = self.shown.tick(seconds * 1.8) || pending;
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        self.case = match id {
            "agrupada" => Case::Grouped,
            "columnas" => Case::Columns,
            "arbol" => Case::Tree,
            _ => return false,
        };
        self.restart();
        true
    }

    fn row(rows: &mut [TableRow], id: usize) -> Option<&mut TableRow> {
        for row in rows {
            if row.id == id {
                return Some(row);
            }
            if let Some(found) = Self::row(&mut row.children, id) {
                return Some(found);
            }
        }
        None
    }

    fn max_scroll(&self) -> f32 {
        let (content, shown) = match self.case {
            Case::Grouped => self.grouped.as_ref().map_or((0.0, 0.0), |parts| {
                (parts.content + 32.0, parts.clip.height)
            }),
            _ => self
                .table
                .as_ref()
                .map_or((0.0, 0.0), |parts| (parts.content, parts.clip.height)),
        };
        (content - shown).max(0.0)
    }

    fn list_at(&self, x: f32, y: f32) -> Option<usize> {
        self.grouped
            .as_ref()?
            .hits
            .iter()
            .find(|(area, _)| contains(area, x, y))
            .map(|(_, id)| *id)
    }

    /// En una sección con marcas, la marca pasa a la fila elegida.
    fn choose(&mut self, id: usize) {
        for section in &mut self.sections {
            let checks = section.rows.iter().any(|r| r.accessory == Accessory::Check);
            if checks && section.rows.iter().any(|r| r.id == id) {
                for row in &mut section.rows {
                    row.accessory = if row.id == id {
                        Accessory::Check
                    } else {
                        Accessory::None
                    };
                }
            }
        }
    }

    fn press(&mut self, hit: TableHit, x: f32) {
        match hit {
            TableHit::Row(id) => {
                table_select(
                    &self.rows,
                    &mut self.selected,
                    &mut self.anchor,
                    id,
                    self.toggle,
                    self.range,
                );
                self.cursor = Some(id);
            }
            TableHit::Disclosure(id) => {
                if let Some(row) = Self::row(&mut self.rows, id) {
                    row.open = !row.open;
                }
            }
            TableHit::Header(column) => {
                self.sort = (column, self.sort.0 != column || !self.sort.1);
                table_sort(&mut self.rows, column, self.sort.1);
            }
            TableHit::Divider(column) => self.dragging = Some((column, x)),
        }
    }

    /// Deja a la vista la fila a la que llegaron las flechas.
    fn follow(&mut self) {
        let Some(parts) = &self.table else {
            return;
        };
        let mut order = Vec::new();
        let mut from = None;
        while let Some(next) = table_step(&self.rows, from, true) {
            if from == Some(next) {
                break;
            }
            order.push(next);
            from = Some(next);
        }
        let Some(line) = self
            .cursor
            .and_then(|id| order.iter().position(|row| *row == id))
        else {
            return;
        };
        let height = (parts.content - 8.0) / order.len().max(1) as f32;
        let top = height * line as f32;
        let shown = parts.clip.height - 8.0;
        self.scroll = self.scroll.min(top).max(top + height - shown).max(0.0);
    }

    fn key(&mut self, key: &str) -> bool {
        match key {
            "Ctrl+Click" => {
                self.toggle = true;
                return false;
            }
            "Shift+Click" => {
                self.range = true;
                return false;
            }
            "Escape" if self.offered => {
                self.dismiss();
                return true;
            }
            _ => {}
        }
        if self.case == Case::Grouped {
            let ids: Vec<usize> = self
                .sections
                .iter()
                .flat_map(|section| &section.rows)
                .map(|row| row.id)
                .collect();
            let at = self.marked.and_then(|id| ids.iter().position(|r| *r == id));
            let next = match (key, at) {
                ("ArrowDown", Some(at)) => (at + 1).min(ids.len().saturating_sub(1)),
                ("ArrowUp", Some(at)) => at.saturating_sub(1),
                ("ArrowDown" | "ArrowUp", None) => 0,
                ("Enter" | " ", Some(at)) => {
                    if let Some(id) = ids.get(at) {
                        self.choose(*id);
                    }
                    return true;
                }
                _ => return false,
            };
            self.marked = ids.get(next).copied();
            return true;
        }
        let range = key.starts_with("Shift+");
        match key.trim_start_matches("Shift+") {
            "ArrowDown" | "ArrowUp" => {
                let forward = key.ends_with("Down");
                if let Some(id) = table_step(&self.rows, self.cursor, forward) {
                    table_select(
                        &self.rows,
                        &mut self.selected,
                        &mut self.anchor,
                        id,
                        false,
                        range,
                    );
                    self.cursor = Some(id);
                    self.follow();
                }
            }
            "ArrowRight" | "ArrowLeft" => {
                let open = key.ends_with("Right");
                if let Some(row) = self.cursor.and_then(|id| Self::row(&mut self.rows, id)) {
                    row.open = open && !row.children.is_empty();
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn handle(&mut self, input: Input) -> Response {
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                if let Some((column, last)) = self.dragging {
                    table_resize(&mut self.columns, column, x - last);
                    self.dragging = Some((column, x));
                    pointer = true;
                    true
                } else {
                    let hit = self.table.as_ref().and_then(|t| table_hit(t, x, y));
                    let closing = self.tip.filter(|_| self.offered);
                    pointer = closing.is_some_and(|tip| contains(&tip_close(tip.bounds), x, y))
                        || self.help.is_some_and(|button| contains(&button, x, y))
                        || self.list_at(x, y).is_some()
                        || matches!(
                            hit,
                            Some(
                                TableHit::Header(_)
                                    | TableHit::Divider(_)
                                    | TableHit::Disclosure(_)
                            )
                        );
                    self.hover_help(x, y)
                }
            }
            Input::Down { x, y } => {
                // Lo que está bajo el consejo no recibe el clic.
                let tip = self.tip.filter(|_| self.offered);
                let inside = tip.filter(|tip| contains(&tip.bounds, x, y));
                if let Some(tip) = inside {
                    if contains(&tip_close(tip.bounds), x, y) {
                        self.dismiss();
                    }
                } else if self.help.is_some_and(|button| contains(&button, x, y)) {
                    self.offer();
                } else if self.case == Case::Grouped {
                    self.marked = self.list_at(x, y);
                } else if let Some(hit) = self.table.as_ref().and_then(|t| table_hit(t, x, y)) {
                    self.press(hit, x);
                } else if self
                    .table
                    .as_ref()
                    .is_some_and(|parts| contains(&clip(parts), x, y))
                {
                    self.selected.clear();
                }
                let on_help = self.help.is_some_and(|button| contains(&button, x, y));
                if self.offered && inside.is_none() && !on_help {
                    self.dismiss();
                }
                self.toggle = false;
                self.range = false;
                true
            }
            Input::Up { x, y } => {
                self.dragging = None;
                if let Some(id) = self.marked.take()
                    && self.list_at(x, y) == Some(id)
                {
                    self.choose(id);
                }
                true
            }
            Input::Wheel { delta, .. } => {
                let before = self.scroll;
                self.scroll = (self.scroll + delta).clamp(0.0, self.max_scroll());
                self.scroll != before
            }
            Input::Leave => {
                self.dragging = None;
                let open = self.offered;
                self.dismiss();
                self.marked.take().is_some() || open
            }
            Input::Key { key } => self.key(&key),
        };
        Response { redraw, pointer }
    }
}

fn clip(parts: &TableParts) -> Rect {
    parts.clip
}

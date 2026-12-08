//! Qué pasa al pasar, pulsar, escribir y desplazar.

use dokka_dropdown_menu::{DropdownRow, DropdownStyle, dropdown_menu_hit, dropdown_menu_next};
use dokka_liquid::Glide;
use dokka_scene::{Color, Rect};
use dokka_toolbar::{
    SegmentedGlide, TOOLBAR_HEIGHT, ToolbarBackground, ToolbarGroup, ToolbarHit, ToolbarPress,
    ToolbarProps, ToolbarSearch, ToolbarSide, toolbar_button, toolbar_hit, toolbar_layout,
    toolbar_overflow_item, toolbar_overflow_rows, toolbar_position,
};
use dokka_web_canvas::{Input, Response, contains, site_is_dark};

use crate::content::Content;
use crate::groups::{self, Window};
use crate::menu::{Menu, actions};
use crate::paint::colors;

const MARGIN: f32 = 20.0;
const NOTICE: f32 = 1.4;
/// `Glide` se detiene cerca de su meta en unidades grandes.
const FULL: f32 = 100.0;
const SEARCH_SPEED: f32 = 1.8;
/// El grupo de iconos o lista, en la ventana de archivos.
const VIEW: usize = 1;

pub(crate) struct ToolbarDemo {
    shown: Window,
    pub background: ToolbarBackground,
    scroll: f32,
    as_list: bool,
    /// La marca de iconos o lista.
    pub view: SegmentedGlide,
    deeper: bool,
    hovered: Option<ToolbarHit>,
    /// Lo pulsado, mientras no se suelte.
    held: Option<ToolbarHit>,
    /// El tirón de cada grupo.
    pub presses: [ToolbarPress; 5],
    /// La lente de la cápsula de acciones que se está pulsando.
    lens: Option<(usize, SegmentedGlide)>,
    search: Glide,
    searching: bool,
    pub query: String,
    pub query_width: f32,
    pub menu: Option<Menu>,
    pub notice: Option<(String, f32)>,
    clock: f32,
    last_frame: Option<f64>,
}

const REDRAW: Response = Response {
    redraw: true,
    pointer: false,
};

fn text_color() -> Color {
    colors(site_is_dark()).0.menu.text
}

impl ToolbarDemo {
    pub(crate) fn new() -> Self {
        Self {
            shown: Window::Files,
            background: ToolbarBackground::default(),
            scroll: 0.0,
            as_list: false,
            view: SegmentedGlide::at(0, 2),
            deeper: false,
            hovered: None,
            held: None,
            presses: [ToolbarPress::default(); 5],
            lens: None,
            search: Glide::at(0.0),
            searching: false,
            query: String::new(),
            query_width: 0.0,
            menu: None,
            notice: None,
            clock: 0.0,
            last_frame: None,
        }
    }

    pub(crate) fn window_bounds(size: (f32, f32)) -> Rect {
        let width = (size.0 - MARGIN * 2.0).min(660.0);
        Rect {
            x: (size.0 - width) / 2.0,
            y: MARGIN,
            width,
            height: size.1 - MARGIN * 2.0,
        }
    }

    pub(crate) fn groups(&self) -> Vec<ToolbarGroup> {
        groups::of(self.shown, self.deeper, self.as_list)
    }

    pub(crate) fn props<'a>(
        &'a self,
        size: (f32, f32),
        groups: &'a [ToolbarGroup],
    ) -> ToolbarProps<'a> {
        let window = Self::window_bounds(size);
        let (title, subtitle) = match (self.shown, self.deeper) {
            (Window::Files, false) => ("Documentos", "20 carpetas"),
            (Window::Files, true) => ("Informes", "6 carpetas"),
            (Window::Notes, _) => ("Notas", "103 notas"),
        };
        // El buscador desplegado se come el título en una ventana estrecha.
        let narrow = window.width < 480.0 && self.searching;
        ToolbarProps {
            bounds: Rect {
                height: TOOLBAR_HEIGHT,
                ..window
            },
            title: if narrow { "" } else { title },
            subtitle: if narrow { "" } else { subtitle },
            groups,
            search: Some(ToolbarSearch {
                open: self.search.value() / FULL,
                query: &self.query,
                query_width: self.query_width,
                cursor: self.searching && self.clock % 1.1 < 0.6,
            }),
            hovered: self.hovered,
            opened: self
                .menu
                .as_ref()
                .filter(|menu| menu.drop.is_visible())
                .map(|menu| menu.from),
        }
    }

    pub(crate) fn content(&self, text: Color, size: (f32, f32)) -> Content<'_> {
        Content {
            window: self.shown,
            area: Self::window_bounds(size),
            scroll: self.scroll,
            as_list: self.as_list,
            deeper: self.deeper,
            query: &self.query,
            text,
        }
    }

    fn folder_at(&self, x: f32, y: f32, size: (f32, f32)) -> bool {
        let window = Self::window_bounds(size);
        contains(&window, x, y)
            && y > window.y + TOOLBAR_HEIGHT
            && self.content(text_color(), size).folder_at(x, y)
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        match id {
            "archivos" => self.shown = Window::Files,
            "notas" => self.shown = Window::Notes,
            "flotante" => {
                self.background = ToolbarBackground::Floating;
                return true;
            }
            "fondo" => {
                self.background = ToolbarBackground::Solid;
                return true;
            }
            _ => return false,
        }
        (self.scroll, self.deeper, self.menu) = (0.0, false, None);
        self.presses = [ToolbarPress::default(); 5];
        self.lens = None;
        self.set_search(false);
        true
    }

    /// El grupo donde se elige una opción, si la ventana lo tiene.
    pub(crate) fn choice(&self) -> Option<usize> {
        (self.shown == Window::Files).then_some(VIEW)
    }

    /// La lente de un grupo, si la tiene.
    pub(crate) fn glide(&self, group: usize) -> Option<&SegmentedGlide> {
        if Some(group) == self.choice() {
            return Some(&self.view);
        }
        self.lens
            .as_ref()
            .filter(|(of, _)| *of == group)
            .map(|(_, glide)| glide)
    }

    /// Dónde cae `x` en un grupo, contado en botones.
    fn position(&self, group: usize, x: f32, size: (f32, f32)) -> f32 {
        toolbar_position(&self.props(size, &self.groups()), group, x)
    }

    /// Se pulsa un botón: su grupo se deja jalar y, si es una cápsula de
    /// acciones, se alza la lente.
    fn press_group(&mut self, group: usize, index: usize, x: f32, y: f32, size: (f32, f32)) {
        if let Some(press) = self.presses.get_mut(group) {
            press.press(x, y);
        }
        let at = self.position(group, x, size);
        if Some(group) == self.choice() {
            self.view.press(at);
            return;
        }
        let groups = self.groups();
        let Some(found) = groups.get(group) else {
            return;
        };
        // La navegación se mueve entera, como Nav Pill.
        if found.side == ToolbarSide::Trailing && found.buttons.len() > 1 {
            let mut glide = SegmentedGlide::at(index, found.buttons.len());
            glide.press(at);
            self.lens = Some((group, glide));
        }
    }

    fn show_as(&mut self, index: usize) {
        self.view.set(index);
        let as_list = index == 1;
        if as_list != self.as_list {
            (self.as_list, self.scroll) = (as_list, 0.0);
        }
    }

    fn set_search(&mut self, open: bool) {
        self.searching = open;
        self.search.set_target(if open { FULL } else { 0.0 });
        if !open {
            self.query.clear();
        }
        self.clock = 0.0;
    }

    fn say(&mut self, message: impl Into<String>) {
        self.notice = Some((message.into(), NOTICE));
    }

    fn label(&self, group: usize, index: usize) -> String {
        self.groups()
            .get(group)
            .and_then(|g| g.buttons.get(index))
            .map(|b| b.label.clone())
            .unwrap_or_default()
    }

    fn open_menu(&mut self, hit: ToolbarHit, size: (f32, f32)) {
        let groups = self.groups();
        let props = self.props(size, &groups);
        let (trigger, rows) = match hit {
            ToolbarHit::Overflow => (
                toolbar_layout(&props).overflow,
                toolbar_overflow_rows(&props),
            ),
            ToolbarHit::Button { group, index } => {
                (toolbar_button(&props, group, index), actions())
            }
            _ => return,
        };
        if let Some(trigger) = trigger {
            self.menu = Some(Menu::open(hit, trigger, rows));
            self.hovered = None;
        }
    }

    fn activate(&mut self, hit: ToolbarHit, size: (f32, f32)) {
        match hit {
            ToolbarHit::Search => self.set_search(true),
            ToolbarHit::Clear => self.query.clear(),
            ToolbarHit::Overflow => self.open_menu(hit, size),
            ToolbarHit::Button { group, index } => {
                let label = self.label(group, index);
                match label.as_str() {
                    "Más acciones" => self.open_menu(hit, size),
                    "Iconos" => self.show_as(0),
                    "Lista" => self.show_as(1),
                    "Atrás" if self.shown == Window::Files => {
                        (self.deeper, self.scroll) = (false, 0.0);
                    }
                    "Adelante" => (self.deeper, self.scroll) = (true, 0.0),
                    _ => self.say(label),
                }
            }
        }
    }

    /// Se elige la fila `index` del menú que salió de `from`.
    fn choose(&mut self, from: ToolbarHit, index: usize, message: String, size: (f32, f32)) {
        // Lo escondido tras » hace lo mismo que su botón.
        if from == ToolbarHit::Overflow {
            let groups = self.groups();
            if let Some((group, index)) = toolbar_overflow_item(&self.props(size, &groups), index)
                && self.label(group, index) != "Más acciones"
            {
                self.activate(ToolbarHit::Button { group, index }, size);
                return;
            }
        }
        self.say(message);
    }

    /// El menú abierto se queda con la entrada.
    fn menu_input(&mut self, input: &Input, size: (f32, f32)) -> Option<Response> {
        let window = Self::window_bounds(size);
        let menu = self.menu.as_mut().filter(|menu| menu.drop.is_open())?;
        let area = menu.bounds(window);
        let rows = menu.rows.clone();
        let row = |x, y| dropdown_menu_hit(DropdownStyle::Compact, &rows, area, x, y);
        let mut chosen = None;
        match input {
            Input::Move { x, y } => menu.highlighted = row(*x, *y),
            Input::Down { x, y } => {
                if contains(&area, *x, *y) {
                    chosen = row(*x, *y);
                } else {
                    menu.drop.set(false);
                }
            }
            Input::Key { key } => match key.as_str() {
                "ArrowDown" | "ArrowUp" => {
                    let down = key == "ArrowDown";
                    menu.highlighted = dropdown_menu_next(&rows, menu.highlighted, down);
                }
                "Enter" => chosen = menu.highlighted,
                "Escape" => menu.drop.set(false),
                _ => {}
            },
            Input::Up { .. } | Input::Leave | Input::Wheel { .. } => {}
        }
        let pointer = menu.highlighted.is_some();
        if let Some(index) = chosen
            && let Some(DropdownRow::Item(item)) = rows.get(index)
        {
            let from = menu.from;
            menu.drop.set(false);
            self.choose(from, index, item.label.clone(), size);
        }
        Some(Response {
            redraw: true,
            pointer,
        })
    }

    /// Suelta lo que se mantenga. Devuelve el botón donde quedó la lente.
    fn release_all(&mut self) -> Option<ToolbarHit> {
        for press in &mut self.presses {
            press.release();
        }
        if self.view.is_pressed() {
            let index = self.view.release();
            self.show_as(index);
            self.held = None;
        }
        let (group, glide) = self.lens.as_mut().filter(|(_, g)| g.is_pressed())?;
        let index = glide.release();
        Some(ToolbarHit::Button {
            group: *group,
            index,
        })
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        if let Some(response) = self.menu_input(&input, size) {
            return response;
        }
        let at = |demo: &Self, x, y| toolbar_hit(&demo.props(size, &demo.groups()), x, y);
        match input {
            Input::Move { x, y } => {
                let hit = at(self, x, y);
                let changed = hit != self.hovered;
                self.hovered = hit;
                let mut dragging = false;
                let mut held = None;
                for (group, press) in self.presses.iter_mut().enumerate() {
                    if press.is_held() {
                        press.drag(x, y);
                        (held, dragging) = (Some(group), true);
                    }
                }
                if let Some(group) = held {
                    let at = self.position(group, x, size);
                    if Some(group) == self.choice() {
                        self.view.drag(at);
                    } else if let Some((_, glide)) =
                        self.lens.as_mut().filter(|(of, _)| *of == group)
                    {
                        glide.drag(at);
                    }
                }
                Response {
                    redraw: changed || dragging,
                    pointer: hit.is_some() || self.folder_at(x, y, size),
                }
            }
            Input::Down { x, y } => {
                let hit = at(self, x, y);
                self.held = hit;
                match hit {
                    Some(ToolbarHit::Button { group, index }) => {
                        self.press_group(group, index, x, y, size);
                    }
                    Some(_) => {}
                    None => {
                        if self.searching && self.query.is_empty() {
                            self.set_search(false);
                        }
                        if self.folder_at(x, y, size) {
                            (self.deeper, self.scroll) = (true, 0.0);
                        }
                    }
                }
                REDRAW
            }
            Input::Up { x, y } => {
                let slid = self.release_all();
                let released = at(self, x, y);
                let held = self.held.take();
                // Con lente manda donde quedó, si se suelta cerca de la barra.
                let near = y < Self::window_bounds(size).y + TOOLBAR_HEIGHT + 12.0;
                match slid {
                    Some(hit) if near => self.activate(hit, size),
                    Some(_) => {}
                    None => {
                        if let Some(held) = held
                            && released == Some(held)
                        {
                            self.activate(held, size);
                        }
                    }
                }
                REDRAW
            }
            Input::Leave => {
                self.release_all();
                (self.hovered, self.held) = (None, None);
                REDRAW
            }
            Input::Wheel { delta, .. } => {
                let furthest = self.content(text_color(), size).furthest();
                let scroll = (self.scroll + delta).clamp(0.0, furthest);
                let moved = scroll != self.scroll;
                self.scroll = scroll;
                Response {
                    redraw: moved,
                    pointer: false,
                }
            }
            Input::Key { key } => self.key(&key, size),
        }
    }

    /// Los botones a la vista, en orden, para las flechas.
    fn order(&self, size: (f32, f32)) -> Vec<ToolbarHit> {
        let groups = self.groups();
        let layout = toolbar_layout(&self.props(size, &groups));
        let mut order = Vec::new();
        for (group, area) in layout.groups.iter().enumerate() {
            let Some(buttons) = groups.get(group).filter(|_| area.is_some()) else {
                continue;
            };
            order.extend(
                buttons
                    .buttons
                    .iter()
                    .enumerate()
                    .filter(|(_, button)| !button.disabled)
                    .map(|(index, _)| ToolbarHit::Button { group, index }),
            );
        }
        order.extend(layout.overflow.map(|_| ToolbarHit::Overflow));
        order.push(ToolbarHit::Search);
        order
    }

    fn key(&mut self, key: &str, size: (f32, f32)) -> Response {
        if self.searching {
            match key {
                "Escape" => self.set_search(false),
                "Backspace" => {
                    self.query.pop();
                }
                _ if key.chars().count() == 1 && self.query.chars().count() < 18 => {
                    self.query.push_str(key);
                }
                _ => return Response::default(),
            }
            self.scroll = 0.0;
            return REDRAW;
        }
        match key {
            "ArrowRight" | "ArrowLeft" => {
                let order = self.order(size);
                let count = order.len();
                let now = self
                    .hovered
                    .and_then(|hit| order.iter().position(|&other| other == hit));
                let next = match now {
                    Some(i) if key == "ArrowRight" => (i + 1) % count,
                    Some(i) => (i + count - 1) % count,
                    None => 0,
                };
                self.hovered = order.get(next).copied();
            }
            "Enter" | " " => {
                let Some(hit) = self.hovered else {
                    return Response::default();
                };
                self.activate(hit, size);
            }
            _ => return Response::default(),
        }
        REDRAW
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self.last_frame.map_or(1.0 / 60.0, |last| {
            ((now_ms - last) / 1000.0).clamp(0.0, 0.05) as f32
        });
        let mut moving = false;
        for press in &mut self.presses {
            moving |= press.tick(seconds);
        }
        moving |= self.view.tick(seconds);
        if let Some((_, glide)) = &mut self.lens {
            moving |= glide.tick(seconds);
            if !glide.is_pressed() && glide.lift() <= 0.0 {
                self.lens = None;
                moving = true;
            }
        }
        // El buscador se despliega ágil.
        let mut left = seconds * SEARCH_SPEED;
        while left > 0.0 {
            moving |= self.search.tick(left.min(0.05));
            left -= 0.05;
        }
        if let Some(menu) = &mut self.menu {
            moving |= menu.drop.tick(seconds);
            if !menu.drop.is_open() && !menu.drop.is_visible() {
                self.menu = None;
                moving = true;
            }
        }
        if let Some((_, left)) = &mut self.notice {
            *left -= seconds;
            moving = true;
            if *left <= 0.0 {
                self.notice = None;
            }
        }
        // El cursor del buscador parpadea.
        if self.searching {
            self.clock += seconds;
            moving = true;
        }
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

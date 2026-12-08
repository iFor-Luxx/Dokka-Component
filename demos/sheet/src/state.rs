//! Qué pasa al pasar, pulsar y escribir.

use dokka_dropdown_list::{dropdown_list_hit, dropdown_list_menu_bounds};
use dokka_scene::Rect;
use dokka_sheet::{
    SheetDrawer, SheetHit, SheetMotion, SheetParts, SheetPlace, SheetProps, SheetRole,
    sheet_choice, sheet_hit, sheet_key,
};
use dokka_switch::Lens;
use dokka_text_field::TextEdit;
use dokka_web_canvas::{Input, Response, contains};

use crate::cases::{Case, FOLDERS};

const MOST: usize = 28;

const NOWHERE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 0.0,
    height: 0.0,
};

pub(crate) struct SheetDemo {
    pub case: Case,
    pub step: usize,
    pub motion: Option<SheetMotion>,
    /// La hoja de abajo, en lugar de `motion`.
    pub drawer: Option<SheetDrawer>,
    pub switches: [Lens; 3],
    /// La hoja recién abierta aún no sabe su alto.
    pub unsized_yet: bool,
    pub name: TextEdit,
    pub folder: usize,
    pub hide: bool,
    pub usage: usize,
    /// El menú de carpetas abierto y su opción resaltada.
    pub menu: Option<Option<usize>>,
    pub hovered: Option<SheetHit>,
    pub held: Option<SheetHit>,
    /// La hoja y la ventana tal como se pintaron.
    pub shown: Option<SheetParts>,
    pub window: Rect,
    pub opener: Rect,
    pub over_opener: bool,
    pub clock: f32,
    /// Fotogramas de más para que arranque un cambio de alto.
    settle: u8,
    last_frame: Option<f64>,
}

impl SheetDemo {
    pub(crate) fn new() -> Self {
        let mut demo = Self {
            case: Case::default(),
            step: 0,
            motion: None,
            drawer: None,
            switches: [Lens::at(true), Lens::at(false), Lens::at(false)],
            unsized_yet: false,
            name: TextEdit::default(),
            folder: 0,
            hide: true,
            usage: 0,
            menu: None,
            hovered: None,
            held: None,
            shown: None,
            window: NOWHERE,
            opener: NOWHERE,
            over_opener: false,
            clock: 0.0,
            settle: 0,
            last_frame: None,
        };
        demo.open();
        demo
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        self.case = match id {
            "guardar" => Case::Save,
            "novedades" => Case::News,
            "pasos" => Case::Steps,
            "inferior" => Case::Bottom,
            _ => return false,
        };
        self.open();
        true
    }

    fn open(&mut self) {
        let bottom = self.case == Case::Bottom;
        self.motion = (!bottom).then(|| SheetMotion::open(0.0));
        // Su alto lo pone el primer pintado.
        self.drawer = bottom.then(|| SheetDrawer::open(1.0, 1.0));
        self.unsized_yet = true;
        self.step = 0;
        self.name = TextEdit::new(if self.case == Case::Save {
            "Informe"
        } else {
            ""
        });
        self.name.select_all();
        self.menu = None;
        self.hovered = None;
        self.held = None;
        self.shown = None;
        self.clock = 0.0;
    }

    /// Abierta y sin estar yéndose.
    fn active(&self) -> bool {
        self.motion.is_some_and(|motion| !motion.is_closing())
            || self.drawer.is_some_and(|drawer| !drawer.is_closing())
    }

    fn at(&self, x: f32, y: f32) -> Option<SheetHit> {
        if !self.active() {
            return None;
        }
        let sample = self.sample();
        let props = SheetProps {
            buttons: &sample.buttons,
            ..SheetProps::default()
        };
        let parts = self.shown.as_ref()?;
        let Some(drawer) = self.drawer else {
            return sheet_hit(parts, &props, x, y);
        };
        // Los botones solo se hunden con la hoja; las filas además suben al crecer.
        let y = y - drawer.sunk();
        if let Some(hit @ SheetHit::Button(_)) = sheet_hit(parts, &props, x, y) {
            return Some(hit);
        }
        let buttons = parts.buttons.first()?.0.bounds.y;
        let grown = drawer.height() - parts.glass.bounds.height;
        (y < buttons)
            .then(|| sheet_hit(parts, &props, x, y + grown))
            .flatten()
            .filter(|hit| !matches!(hit, SheetHit::Button(_)))
    }

    /// El punto está en la hoja de abajo, fuera de sus controles: se puede jalar.
    fn on_drawer(&self, x: f32, y: f32) -> bool {
        let (Some(drawer), Some(parts)) = (self.drawer, self.shown.as_ref()) else {
            return false;
        };
        let rest = parts.glass.bounds;
        let top = rest.y + rest.height - drawer.height() + drawer.sunk();
        self.active() && x >= rest.x && x < rest.x + rest.width && y >= top
    }

    pub(crate) fn place(&self) -> SheetPlace {
        if self.case == Case::Bottom {
            SheetPlace::Bottom
        } else {
            SheetPlace::Hanging
        }
    }

    /// Dónde está el menú de carpetas.
    pub(crate) fn menu_bounds(&self) -> Option<Rect> {
        let button = sheet_choice(self.shown.as_ref()?, 1)?;
        Some(dropdown_list_menu_bounds(
            button,
            FOLDERS.len(),
            self.folder,
            self.window,
        ))
    }

    fn close(&mut self) {
        if let Some(motion) = &mut self.motion {
            motion.close();
        }
        if let Some(drawer) = &mut self.drawer {
            drawer.close();
        }
        self.menu = None;
    }

    fn press(&mut self, index: usize) {
        let Some(role) = self.sample().buttons.get(index).map(|button| button.role) else {
            return;
        };
        let last = self.case != Case::Steps || self.step >= 2;
        match role {
            SheetRole::Back => self.step = self.step.saturating_sub(1),
            SheetRole::Default if !last => self.step += 1,
            _ => self.close(),
        }
        self.hovered = None;
        self.clock = 0.0;
    }

    fn click(&mut self, hit: SheetHit) {
        match hit {
            SheetHit::Button(index) => self.press(index),
            SheetHit::Clear(_) => self.name.clear(),
            SheetHit::Choice(_) => self.menu = Some(Some(self.folder)),
            SheetHit::Mark(index) => {
                if self.case == Case::Bottom {
                    if let Some(lens) = self.switches.get_mut(index) {
                        lens.set(!lens.is_on());
                    }
                } else if self.case == Case::Save {
                    self.hide = !self.hide;
                } else {
                    self.usage = index;
                }
            }
            SheetHit::Field(_) => {}
        }
    }

    fn menu_key(&mut self, lit: Option<usize>, key: &str) -> bool {
        let at = lit.unwrap_or(self.folder);
        match key {
            "ArrowUp" => self.menu = Some(Some(at.saturating_sub(1))),
            "ArrowDown" => self.menu = Some(Some((at + 1).min(FOLDERS.len() - 1))),
            "Enter" => {
                self.folder = at;
                self.menu = None;
            }
            "Escape" => self.menu = None,
            _ => return false,
        }
        true
    }

    fn key(&mut self, key: &str) -> bool {
        if !self.active() {
            return false;
        }
        if let Some(lit) = self.menu {
            return self.menu_key(lit, key);
        }
        if let Some(index) = sheet_key(&self.sample().buttons, key) {
            self.press(index);
            return true;
        }
        // Escape cierra aunque ese paso no tenga botón de cancelar.
        if key == "Escape" {
            self.close();
            return true;
        }
        if self.field().is_none() {
            return false;
        }
        let (extend, name) = match key.strip_prefix("Shift+") {
            Some(name) => (true, name),
            None => (false, key),
        };
        match name {
            "Backspace" => self.name.backspace(),
            "Delete" => self.name.delete(),
            "ArrowLeft" => self.name.left(extend),
            "ArrowRight" => self.name.right(extend),
            "Home" => self.name.home(extend),
            "End" => self.name.end(extend),
            "Ctrl+a" | "Ctrl+A" => self.name.select_all(),
            _ if name.chars().count() == 1 => {
                if self.name.text().chars().count() < MOST || self.name.selection().is_some() {
                    self.name.insert(name);
                }
            }
            _ => return false,
        }
        self.clock = 0.0;
        true
    }

    fn up(&mut self, x: f32, y: f32) {
        let held = self.held.take();
        if let Some(drawer) = &mut self.drawer
            && drawer.is_held()
        {
            drawer.release();
            return;
        }
        if let Some(_lit) = self.menu {
            let option = self
                .menu_bounds()
                .and_then(|menu| dropdown_list_hit(menu, FOLDERS.len(), x, y));
            // Al soltar sobre la casilla que lo abrió, el menú sigue abierto.
            if held.is_none() {
                if let Some(option) = option {
                    self.folder = option;
                }
                self.menu = None;
            }
        } else if !self.active() && contains(&self.opener, x, y) {
            self.open();
        } else if let Some(hit) = held
            && Some(hit) == self.at(x, y)
        {
            self.click(hit);
        }
    }

    pub(crate) fn handle(&mut self, input: Input, _size: (f32, f32)) -> Response {
        let redraw = match input {
            Input::Move { x, y } => {
                if let Some(drawer) = &mut self.drawer {
                    drawer.drag(y);
                }
                if self.menu.is_some() {
                    let option = self
                        .menu_bounds()
                        .and_then(|menu| dropdown_list_hit(menu, FOLDERS.len(), x, y));
                    self.menu = Some(option);
                    self.hovered = None;
                } else {
                    self.hovered = self.at(x, y);
                }
                self.over_opener = !self.active() && contains(&self.opener, x, y);
                true
            }
            Input::Down { x, y } => {
                if self.menu.is_none() {
                    self.hovered = self.at(x, y);
                    self.held = self.hovered;
                    if self.held.is_none()
                        && self.on_drawer(x, y)
                        && let Some(drawer) = &mut self.drawer
                    {
                        drawer.press(y);
                    }
                }
                true
            }
            Input::Up { x, y } => {
                self.up(x, y);
                true
            }
            Input::Leave => {
                if let Some(drawer) = &mut self.drawer {
                    drawer.release();
                }
                self.hovered = None;
                self.held = None;
                self.over_opener = false;
                true
            }
            Input::Key { key } => self.key(&key),
            Input::Wheel { .. } => false,
        };
        self.settle = 2;
        Response {
            redraw,
            pointer: self.over_opener
                || self.menu.flatten().is_some()
                || self
                    .hovered
                    .is_some_and(|hit| !matches!(hit, SheetHit::Field(_))),
        }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let mut moving = false;
        if let Some(motion) = &mut self.motion {
            moving = motion.tick(seconds);
            if motion.is_gone() {
                self.motion = None;
                self.shown = None;
                moving = false;
            }
        }
        if let Some(drawer) = &mut self.drawer {
            moving |= drawer.tick(seconds);
            if drawer.is_gone() {
                self.drawer = None;
                self.shown = None;
            }
        }
        for lens in &mut self.switches {
            moving |= lens.tick(seconds);
        }
        // El cursor del campo parpadea mientras la hoja esté abierta.
        if self.field().is_some() && self.active() {
            self.clock += seconds;
            moving = true;
        }
        if self.settle > 0 {
            self.settle -= 1;
            moving = true;
        }
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

//! Qué pasa al pasar, pulsar y escribir.

use dokka_alert::{AlertHit, AlertMotion, AlertParts, alert_hit, alert_key};
use dokka_scene::Rect;
use dokka_text_field::TextEdit;
use dokka_web_canvas::{Input, Response, contains};

use crate::cases::Case;

const PASSWORD: &str = "1234";
const MOST: usize = 24;

pub(crate) struct AlertDemo {
    pub case: Case,
    pub motion: Option<AlertMotion>,
    pub checked: bool,
    pub edit: TextEdit,
    pub hovered: Option<AlertHit>,
    pub held: Option<AlertHit>,
    /// La alerta tal como se pintó.
    pub shown: Option<AlertParts>,
    pub opener: Rect,
    pub over_opener: bool,
    pub clock: f32,
    last_frame: Option<f64>,
}

impl AlertDemo {
    pub(crate) fn new() -> Self {
        Self {
            case: Case::default(),
            motion: Some(AlertMotion::open()),
            checked: false,
            edit: TextEdit::default(),
            hovered: None,
            held: None,
            shown: None,
            opener: Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            },
            over_opener: false,
            clock: 0.0,
            last_frame: None,
        }
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        self.case = match id {
            "confirmar" => Case::Confirm,
            "destructiva" => Case::Destructive,
            "contrasena" => Case::Password,
            _ => return false,
        };
        self.open();
        true
    }

    fn open(&mut self) {
        self.motion = Some(AlertMotion::open());
        self.checked = false;
        self.edit.clear();
        self.hovered = None;
        self.held = None;
        self.shown = None;
        self.clock = 0.0;
    }

    /// Abierta y sin estar yéndose.
    fn active(&self) -> bool {
        self.motion.is_some_and(|motion| !motion.is_closing())
    }

    fn at(&self, x: f32, y: f32) -> Option<AlertHit> {
        if !self.active() {
            return None;
        }
        alert_hit(self.shown.as_ref()?, x, y)
    }

    fn press(&mut self, index: usize) {
        let Some(motion) = &mut self.motion else {
            return;
        };
        // "Desbloquear" solo cierra con la contraseña buena.
        if self.case == Case::Password && index == 1 && self.edit.text() != PASSWORD {
            motion.shake();
            self.edit.select_all();
            return;
        }
        motion.close();
    }

    fn key(&mut self, key: &str) -> bool {
        if !self.active() {
            return false;
        }
        if let Some(index) = alert_key(&self.case.sample().buttons, key) {
            self.press(index);
            return true;
        }
        if self.case != Case::Password {
            return false;
        }
        let (extend, name) = match key.strip_prefix("Shift+") {
            Some(name) => (true, name),
            None => (false, key),
        };
        match name {
            "Backspace" => self.edit.backspace(),
            "Delete" => self.edit.delete(),
            "ArrowLeft" => self.edit.left(extend),
            "ArrowRight" => self.edit.right(extend),
            "Home" => self.edit.home(extend),
            "End" => self.edit.end(extend),
            "Ctrl+a" | "Ctrl+A" => self.edit.select_all(),
            _ if name.chars().count() == 1 => {
                if self.edit.text().chars().count() < MOST || self.edit.selection().is_some() {
                    self.edit.insert(name);
                }
            }
            _ => return false,
        }
        self.clock = 0.0;
        true
    }

    pub(crate) fn handle(&mut self, input: Input, _size: (f32, f32)) -> Response {
        let redraw = match input {
            Input::Move { x, y } => {
                self.hovered = self.at(x, y);
                self.over_opener = !self.active() && contains(&self.opener, x, y);
                true
            }
            Input::Down { x, y } => {
                self.hovered = self.at(x, y);
                self.held = self.hovered;
                true
            }
            Input::Up { x, y } => {
                let held = self.held.take();
                if !self.active() && contains(&self.opener, x, y) {
                    self.open();
                } else if held.is_some() && held == self.at(x, y) {
                    match held {
                        Some(AlertHit::Button(index)) => self.press(index),
                        Some(AlertHit::Check) => self.checked = !self.checked,
                        Some(AlertHit::Clear) => self.edit.clear(),
                        _ => {}
                    }
                }
                true
            }
            Input::Leave => {
                self.hovered = None;
                self.held = None;
                self.over_opener = false;
                true
            }
            Input::Key { key } => self.key(&key),
            Input::Wheel { .. } => false,
        };
        Response {
            redraw,
            pointer: self.over_opener
                || matches!(
                    self.hovered,
                    Some(AlertHit::Button(_) | AlertHit::Check | AlertHit::Clear)
                ),
        }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let first = self.last_frame.is_none();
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
        // El cursor del campo parpadea mientras la alerta esté abierta.
        if self.case == Case::Password && self.active() {
            self.clock += seconds;
            moving = true;
        }
        // El primer fotograma tras una pausa no avanza: hace falta otro.
        moving |= first && self.motion.is_some();
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

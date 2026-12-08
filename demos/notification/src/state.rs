//! Qué hay a la vista y qué pasa al pasar, pulsar, jalar y escribir.

use dokka_liquid::Glide;
use dokka_notification::{
    NotificationBloom, NotificationHit, NotificationMotion, NotificationParts, NotificationRipple,
};
use dokka_scene::Rect;
use dokka_text_field::TextEdit;
use dokka_web_canvas::{Input, Response, contains};

use crate::gather::Picture;
use crate::messages::{ARRIVING, GROUP, Message, WAITING};

/// `Glide` se detiene cerca de su meta en unidades grandes.
pub(crate) const FULL: f32 = 100.0;
const STAYS: f32 = 5.0;
const MOST: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Style {
    #[default]
    Banner,
    Actions,
    Stacked,
    /// Brota en su sitio, con el fondo recogiéndose.
    Bloom,
}

pub(crate) struct Item {
    pub id: usize,
    pub message: &'static Message,
    pub motion: NotificationMotion,
    /// Su altura en la pantalla; sin ella todavía no se ha colocado.
    pub y: Option<Glide>,
    /// La ✕ abierta en "Borrar todo".
    pub clear: Glide,
    /// Solo en el estilo que brota.
    pub bloom: Option<NotificationBloom>,
}

impl Item {
    /// Brota y no la han jalado: se va donde está, sin deslizarse.
    pub(crate) fn fades(&self) -> bool {
        self.bloom.is_some() && self.motion.is_leaving() && !self.motion.is_thrown()
    }
}

/// Una notificación tal como se pintó, para saber qué se pulsa.
pub(crate) struct Shown {
    pub id: usize,
    pub parts: NotificationParts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Card(usize, NotificationHit),
    Less,
    Again,
}

pub(crate) struct NotificationDemo {
    pub style: Style,
    pub items: Vec<Item>,
    /// El grupo desplegado, de 0 a `FULL`.
    pub open: Glide,
    pub opened: bool,
    pub reply: Option<(usize, TextEdit)>,
    pub hovered: Option<Target>,
    held: Option<Target>,
    next: usize,
    pub shown: Vec<Shown>,
    pub less: Option<Rect>,
    pub again: Rect,
    pub clock: f32,
    pub ripple: Option<NotificationRipple>,
    /// El fondo fotografiado para el efecto en curso.
    pub picture: Option<Picture>,
    /// Fotogramas que faltan para que las posiciones se pongan al día.
    pub settle: u8,
    last_frame: Option<f64>,
}

impl NotificationDemo {
    pub(crate) fn new() -> Self {
        let mut demo = Self {
            style: Style::default(),
            items: Vec::new(),
            open: Glide::at(0.0),
            opened: false,
            reply: None,
            hovered: None,
            held: None,
            next: 0,
            shown: Vec::new(),
            less: None,
            again: Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            },
            clock: 0.0,
            ripple: None,
            picture: None,
            settle: 2,
            last_frame: None,
        };
        demo.restart();
        demo
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        let style = match id {
            "banner" => Style::Banner,
            "acciones" => Style::Actions,
            "apiladas" => Style::Stacked,
            "brotar" => Style::Bloom,
            _ => return false,
        };
        self.style = style;
        self.restart();
        true
    }

    fn restart(&mut self) {
        self.items.clear();
        self.shown.clear();
        self.reply = None;
        self.hovered = None;
        self.held = None;
        self.open = Glide::at(0.0);
        self.opened = false;
        self.settle = 2;
        self.ripple = None;
        self.picture = None;
        match self.style {
            Style::Banner | Style::Bloom => self.send(&ARRIVING[0], Some(STAYS)),
            Style::Actions => self.send(&WAITING, None),
            Style::Stacked => {
                for message in GROUP.iter().rev() {
                    self.send(message, None);
                }
            }
        }
        self.next = 1;
    }

    /// Llega una nueva, arriba.
    fn send(&mut self, message: &'static Message, lifetime: Option<f32>) {
        let id = self.items.iter().map(|item| item.id).max().unwrap_or(0) + 1;
        let blooms = self.style == Style::Bloom;
        if blooms {
            self.ripple = Some(NotificationRipple::default());
            self.picture = None;
        }
        self.items.insert(
            0,
            Item {
                id,
                message,
                motion: if blooms {
                    NotificationMotion::in_place(lifetime)
                } else {
                    NotificationMotion::arrive(lifetime)
                },
                bloom: blooms.then(NotificationBloom::default),
                y: None,
                clear: Glide::at(0.0),
            },
        );
        self.settle = 2;
    }

    fn another(&mut self) {
        if !matches!(self.style, Style::Banner | Style::Bloom) {
            self.restart();
            return;
        }
        if self.items.len() >= MOST
            && let Some(oldest) = self.items.iter_mut().rev().find(|i| !i.motion.is_leaving())
        {
            oldest.motion.leave();
        }
        let message = &ARRIVING[self.next % ARRIVING.len()];
        self.next += 1;
        self.send(message, Some(STAYS));
    }

    fn item(&mut self, id: usize) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    fn stacked_closed(&self) -> bool {
        self.style == Style::Stacked && !self.opened
    }

    fn at(&self, x: f32, y: f32) -> Option<Target> {
        if contains(&self.again, x, y) {
            return Some(Target::Again);
        }
        if self.opened && self.less.is_some_and(|less| contains(&less, x, y)) {
            return Some(Target::Less);
        }
        // Apiladas, solo responde la de delante.
        let reach = if self.stacked_closed() {
            1
        } else {
            self.shown.len()
        };
        self.shown.iter().take(reach).find_map(|shown| {
            dokka_notification::notification_hit(&shown.parts, x, y)
                .map(|hit| Target::Card(shown.id, hit))
        })
    }

    fn hover(&mut self, target: Option<Target>) {
        self.hovered = target;
        let over = match target {
            Some(Target::Card(id, hit)) => Some((id, hit)),
            _ => None,
        };
        let stacked = self.stacked_closed();
        let writing = self.reply.as_ref().map(|(id, _)| *id);
        for item in &mut self.items {
            let mine = over.is_some_and(|(id, _)| id == item.id);
            item.motion.hover(mine || writing == Some(item.id));
            let all = stacked && over == Some((item.id, NotificationHit::Close));
            item.clear.set_target(if all { FULL } else { 0.0 });
        }
        self.settle = 2;
    }

    fn expand(&mut self, opened: bool) {
        self.opened = opened;
        self.open.set_target(if opened { FULL } else { 0.0 });
        self.hover(None);
    }

    fn dismiss(&mut self, id: usize) {
        if self.reply.as_ref().is_some_and(|(of, _)| *of == id) {
            self.reply = None;
        }
        if let Some(item) = self.item(id) {
            item.motion.leave();
        }
        self.settle = 2;
    }

    fn click(&mut self, target: Target) {
        match target {
            Target::Again => self.another(),
            Target::Less => self.expand(false),
            Target::Card(id, hit) => match hit {
                NotificationHit::Close if self.stacked_closed() => {
                    for item in &mut self.items {
                        item.motion.leave();
                    }
                }
                NotificationHit::Close => self.dismiss(id),
                // "Responder" abre la casilla; "Posponer" la aparta.
                NotificationHit::Action(0) => {
                    self.reply = Some((id, TextEdit::default()));
                    self.clock = 0.0;
                    self.settle = 2;
                }
                NotificationHit::Action(_) => self.dismiss(id),
                NotificationHit::Send => self.answer(),
                NotificationHit::Field => {}
                NotificationHit::Body if self.stacked_closed() => self.expand(true),
                NotificationHit::Body if self.reply.is_none() => self.dismiss(id),
                NotificationHit::Body => {}
            },
        }
    }

    fn answer(&mut self) {
        if let Some((id, edit)) = &self.reply
            && !edit.text().trim().is_empty()
        {
            let id = *id;
            self.dismiss(id);
        }
    }

    fn key(&mut self, key: &str) -> bool {
        let Some((id, edit)) = &mut self.reply else {
            return false;
        };
        let (extend, name) = match key.strip_prefix("Shift+") {
            Some(name) => (true, name),
            None => (false, key),
        };
        match name {
            "Enter" => self.answer(),
            "Escape" => {
                let id = *id;
                self.reply = None;
                if let Some(item) = self.item(id) {
                    item.motion.hover(false);
                }
            }
            "Backspace" => edit.backspace(),
            "Delete" => edit.delete(),
            "ArrowLeft" => edit.left(extend),
            "ArrowRight" => edit.right(extend),
            "Home" => edit.home(extend),
            "End" => edit.end(extend),
            "Ctrl+a" | "Ctrl+A" => edit.select_all(),
            _ if name.chars().count() == 1 => {
                if edit.text().chars().count() < 60 || edit.selection().is_some() {
                    edit.insert(name);
                }
            }
            _ => return false,
        }
        self.clock = 0.0;
        self.settle = 2;
        true
    }

    pub(crate) fn handle(&mut self, input: Input, _size: (f32, f32)) -> Response {
        let redraw = match input {
            Input::Move { x, y } => {
                if let Some(Target::Card(id, _)) = self.held
                    && let Some(item) = self.item(id)
                {
                    item.motion.drag(x);
                } else {
                    let target = self.at(x, y);
                    if target != self.hovered {
                        self.hover(target);
                    }
                }
                true
            }
            Input::Down { x, y } => {
                let target = self.at(x, y);
                self.hover(target);
                self.held = target;
                // Se puede jalar por cualquier sitio que no sea un botón.
                if let Some(Target::Card(id, NotificationHit::Body)) = target
                    && !self.stacked_closed()
                    && let Some(item) = self.item(id)
                {
                    item.motion.press(x);
                }
                true
            }
            Input::Up { x, y } => {
                let Some(held) = self.held.take() else {
                    return Response::default();
                };
                let clicked = match held {
                    Target::Card(id, _) => match self.item(id) {
                        Some(item) if item.motion.is_held() => item.motion.release(),
                        _ => self.at(x, y) == Some(held),
                    },
                    _ => self.at(x, y) == Some(held),
                };
                if clicked {
                    self.click(held);
                }
                self.settle = 2;
                true
            }
            Input::Leave => {
                if self.held.is_none() {
                    self.hover(None);
                }
                true
            }
            Input::Key { key } => self.key(&key),
            Input::Wheel { .. } => false,
        };
        Response {
            redraw,
            pointer: self.hovered.is_some(),
        }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let mut moving = self.open.tick(seconds * 1.25);
        for item in &mut self.items {
            moving |= item.motion.tick(seconds);
            let leaving = item.motion.is_leaving();
            if let Some(bloom) = &mut item.bloom {
                moving |= bloom.tick(seconds, leaving);
            }
            moving |= item.clear.tick(seconds * 1.6);
            moving |= item.y.as_mut().is_some_and(|y| y.tick(seconds * 1.25));
        }
        let before = self.items.len();
        if let Some(ripple) = &mut self.ripple {
            if ripple.tick(seconds) {
                moving = true;
            } else {
                self.ripple = None;
                self.picture = None;
            }
        }
        self.items.retain(|item| match &item.bloom {
            Some(bloom) if item.fades() => !bloom.is_gone(),
            _ => !item.motion.is_gone(),
        });
        if self.items.len() != before {
            self.settle = 2;
        }
        if self.reply.is_some() {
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

//! Qué panel está abierto y dónde cuelga.

use dokka_scene::{Rect, Size};
use dokka_theme::menubar as measures;

use crate::view::menubar_cell;
use crate::{MenubarHit, MenubarProps};

/// Separación entre la barra y el panel, y con los bordes de la pantalla.
const GAP: f32 = 8.0;

/// Cuánto hay que quedarse sobre un icono para que su panel se abra solo.
const WAIT: f32 = 0.45;
/// Cuánto aguanta abierto, si lo abrió el cursor, cuando este se va.
const GRACE: f32 = 0.3;

/// El panel abierto, uno a la vez. Se abre al pulsar un icono o al quedarse
/// sobre él; el abierto sin pulsar se cierra solo al irse el cursor.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MenubarOpen {
    current: Option<MenubarHit>,
    /// Lo abrió el cursor al pasar, no una pulsación.
    hovered: bool,
    /// Alguien pulsó: ya no se cierra solo.
    pinned: bool,
    /// El icono sobre el que se está esperando y lo que falta.
    waiting: Option<(MenubarHit, f32)>,
    /// Lo que falta para cerrarse tras irse el cursor.
    leaving: Option<f32>,
}

impl MenubarOpen {
    /// Pulsar un icono abre su panel; pulsarlo otra vez lo cierra. Si lo acaba
    /// de abrir el cursor al pasar, la pulsación lo deja abierto.
    pub fn press(&mut self, hit: MenubarHit) {
        if self.current == Some(hit) && !self.hovered {
            self.close();
            return;
        }
        *self = Self {
            current: Some(hit),
            pinned: true,
            ..Self::default()
        };
    }

    /// El cursor está sobre un icono. Con un panel abierto cambia al instante;
    /// sin él, empieza la espera.
    pub fn hover(&mut self, hit: MenubarHit) {
        self.leaving = None;
        match self.current {
            Some(current) if current != hit => {
                self.current = Some(hit);
                self.hovered = true;
            }
            None if self.waiting.is_none_or(|(waited, _)| waited != hit) => {
                self.waiting = Some((hit, WAIT));
            }
            _ => {}
        }
    }

    /// El cursor está sobre el panel abierto.
    pub fn inside(&mut self) {
        self.waiting = None;
        self.leaving = None;
    }

    /// El cursor no está ni en un icono ni en el panel.
    pub fn away(&mut self) {
        self.waiting = None;
        if self.current.is_some() && !self.pinned && self.leaving.is_none() {
            self.leaving = Some(GRACE);
        }
    }

    /// Se pulsó dentro del panel: se queda abierto.
    pub fn hold(&mut self) {
        self.pinned = true;
        self.leaving = None;
    }

    /// Cierra lo que haya, por ejemplo al pulsar fuera.
    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// Avanza las esperas. Devuelve `true` mientras haya alguna en marcha o
    /// acabe de cumplirse.
    pub fn tick(&mut self, seconds: f32) -> bool {
        if let Some((hit, left)) = self.waiting {
            if left > seconds {
                self.waiting = Some((hit, left - seconds));
            } else {
                *self = Self {
                    current: Some(hit),
                    hovered: true,
                    ..Self::default()
                };
            }
            return true;
        }
        if let Some(left) = self.leaving {
            if left > seconds {
                self.leaving = Some(left - seconds);
            } else {
                self.close();
            }
            return true;
        }
        false
    }

    /// De quién es el panel abierto.
    pub fn current(&self) -> Option<MenubarHit> {
        self.current
    }

    /// `true` si se abrió o se retuvo con una pulsación.
    pub fn is_pinned(&self) -> bool {
        self.pinned
    }
}

/// Dónde va un panel de tamaño `panel`: bajo su icono, centrado en él y sin
/// salirse de una pantalla de ancho `width`.
pub fn menubar_anchor(width: f32, props: &MenubarProps<'_>, hit: MenubarHit, panel: Size) -> Rect {
    let x = menubar_cell(width, props, hit).map_or(GAP, |cell| match hit {
        MenubarHit::Menu => cell.x,
        _ => cell.x + (cell.width - panel.width) / 2.0,
    });
    Rect {
        x: x.min(width - panel.width - GAP).max(GAP).round(),
        y: measures::HEIGHT + GAP,
        width: panel.width,
        height: panel.height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_on_an_icon_opens_it_and_leaving_closes_it() {
        let mut open = MenubarOpen::default();
        open.hover(MenubarHit::Clock);
        open.tick(0.2);
        assert_eq!(open.current(), None);
        open.tick(0.3);
        assert_eq!(open.current(), Some(MenubarHit::Clock));
        open.away();
        open.tick(0.4);
        assert_eq!(open.current(), None);

        open.press(MenubarHit::Clock);
        open.away();
        open.tick(1.0);
        assert_eq!(open.current(), Some(MenubarHit::Clock));
    }

    #[test]
    fn one_panel_at_a_time_and_never_off_screen() {
        let mut open = MenubarOpen::default();
        open.hover(MenubarHit::Clock);
        assert_eq!(open.current(), None);
        open.press(MenubarHit::Clock);
        open.hover(MenubarHit::Menu);
        assert_eq!(open.current(), Some(MenubarHit::Menu));
        open.press(MenubarHit::Menu);
        assert_eq!(open.current(), Some(MenubarHit::Menu));
        open.press(MenubarHit::Menu);
        assert_eq!(open.current(), None);

        let size = Size {
            width: 300.0,
            height: 100.0,
        };
        let props = MenubarProps::default();
        let place = menubar_anchor(600.0, &props, MenubarHit::Clock, size);
        assert!(place.x + place.width <= 600.0 - GAP);
    }
}

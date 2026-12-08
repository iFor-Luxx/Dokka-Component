//! Qué panel está abierto y dónde cuelga.

use dokka_scene::{Rect, Size};
use dokka_theme::menubar as measures;

use crate::view::menubar_cell;
use crate::{MenubarHit, MenubarProps};

/// Separación entre la barra y el panel, y con los bordes de la pantalla.
const GAP: f32 = 8.0;

/// El panel abierto, como en el Mac: uno a la vez.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MenubarOpen {
    current: Option<MenubarHit>,
    /// Lo abrió el cursor al pasar, no una pulsación.
    hovered: bool,
}

impl MenubarOpen {
    /// Pulsar un icono abre su panel; pulsarlo otra vez lo cierra. Si lo acaba
    /// de abrir el cursor al pasar, la pulsación lo deja abierto.
    pub fn press(&mut self, hit: MenubarHit) {
        let close = self.current == Some(hit) && !self.hovered;
        self.current = (!close).then_some(hit);
        self.hovered = false;
    }

    /// Con un panel abierto, pasar a otro icono cambia de panel.
    pub fn hover(&mut self, hit: MenubarHit) {
        if self.current.is_some_and(|current| current != hit) {
            self.hovered = true;
            self.current = Some(hit);
        }
    }

    /// Cierra lo que haya, por ejemplo al pulsar fuera.
    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// De quién es el panel abierto.
    pub fn current(&self) -> Option<MenubarHit> {
        self.current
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

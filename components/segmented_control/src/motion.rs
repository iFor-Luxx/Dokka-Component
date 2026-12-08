//! El movimiento de la pastilla: al pulsar se hincha en lente y va hasta esa
//! opción, se deja arrastrar y al soltar encaja frenando, sin rebotar.

use dokka_liquid::{Glide, Swell};

/// `Glide` trabaja en unidades como píxeles: un segmento son 100.
const UNIT: f32 = 100.0;
/// Arrastre, en segmentos, a partir del cual la lente sigue al cursor.
const DRAGGED: f32 = 0.15;
/// A esta distancia del destino ya puede deshincharse.
const ARRIVED: f32 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentedGlide {
    last: usize,
    selected: usize,
    position: Glide,
    swell: Swell,
    pressed: bool,
    start: f32,
    dragged: bool,
}

impl SegmentedGlide {
    /// Quieto en `selected`, de `count` opciones.
    pub fn at(selected: usize, count: usize) -> Self {
        let last = count.saturating_sub(1);
        let selected = selected.min(last);
        Self {
            last,
            selected,
            position: Glide::at(selected as f32 * UNIT),
            swell: Swell::default(),
            pressed: false,
            start: 0.0,
            dragged: false,
        }
    }

    /// La opción elegida.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Dónde va la pastilla, en segmentos.
    pub fn position(&self) -> f32 {
        self.position.value() / UNIT
    }

    /// Cuánto es ya lente: 0 sólida, 1 del todo.
    pub fn lift(&self) -> f32 {
        self.swell.lift()
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    fn nearest(&self, at: f32) -> usize {
        (at.max(0.0).round() as usize).min(self.last)
    }

    /// Se pulsa en `at` (ver `segmented_position`): va a esa opción.
    pub fn press(&mut self, at: f32) {
        self.pressed = true;
        self.dragged = false;
        self.start = at;
        self.position.set_target(self.nearest(at) as f32 * UNIT);
        self.swell.press();
    }

    /// Con el botón pulsado, sigue al cursor.
    pub fn drag(&mut self, at: f32) {
        if self.pressed && (self.dragged || (at - self.start).abs() > DRAGGED) {
            self.dragged = true;
            self.start = at;
            let at = at.clamp(0.0, self.last as f32);
            self.position = Glide::at(at * UNIT);
        }
    }

    /// Se suelta: queda en la opción más cercana al cursor y la devuelve.
    pub fn release(&mut self) -> usize {
        if self.pressed {
            self.pressed = false;
            self.set(self.nearest(self.start));
        }
        self.selected
    }

    /// Cambia sin pulsar (teclado o la propia app); viaja igual.
    pub fn set(&mut self, index: usize) {
        self.selected = index.min(self.last);
        self.position.set_target(self.selected as f32 * UNIT);
    }

    /// Avanza `seconds`; `true` mientras siga cambiando.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let moving = !(self.pressed && self.dragged) && self.position.tick(seconds);
        let target = if self.pressed {
            self.nearest(self.start)
        } else {
            self.selected
        };
        if self.pressed || (self.position() - target as f32).abs() > ARRIVED {
            self.swell.press();
        } else {
            self.swell.release();
        }
        self.swell.tick(seconds) || moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rest(glide: &mut SegmentedGlide) {
        assert!((0..300).any(|_| !glide.tick(1.0 / 60.0)));
    }

    #[test]
    fn a_click_travels_and_settles() {
        let mut glide = SegmentedGlide::at(0, 4);
        glide.press(2.1);
        glide.tick(0.05);
        assert!(glide.lift() > 0.0);
        assert_eq!(glide.release(), 2);
        rest(&mut glide);
        assert_eq!((glide.position(), glide.lift()), (2.0, 0.0));
    }

    #[test]
    fn dragging_follows_and_snaps_to_the_nearest() {
        let mut glide = SegmentedGlide::at(0, 3);
        glide.press(0.0);
        glide.drag(1.7);
        assert_eq!(glide.position(), 1.7);
        assert_eq!(glide.release(), 2);
        rest(&mut glide);
        assert_eq!(glide.position(), 2.0);
    }
}

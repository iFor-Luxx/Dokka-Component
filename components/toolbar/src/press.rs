//! Pulsar un grupo: se hincha, se deja jalar como una goma y vuelve a su sitio
//! frenando, sin rebotar.

use dokka_liquid::{Glide, Swell};

/// Lo más que se aparta de su sitio al jalarlo.
const MAX_PULL: f32 = 11.0;
/// Cuánto hay que jalar para acercarse a ese máximo.
const RESISTANCE: f32 = 42.0;
/// Lo rápido que vuelve.
const RETURN_SPEED: f32 = 2.0;

/// El estado de un grupo pulsado. Tu aplicación guarda uno por grupo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolbarPress {
    swell: Swell,
    x: Glide,
    y: Glide,
    /// Dónde se pulsó, mientras se mantiene.
    grip: Option<(f32, f32)>,
}

impl Default for ToolbarPress {
    fn default() -> Self {
        Self {
            swell: Swell::default(),
            x: Glide::at(0.0),
            y: Glide::at(0.0),
            grip: None,
        }
    }
}

impl ToolbarPress {
    /// Se pulsa en el punto.
    pub fn press(&mut self, x: f32, y: f32) {
        self.grip = Some((x, y));
        self.swell.press();
    }

    /// El cursor se mueve; solo jala el grupo si está pulsado.
    pub fn drag(&mut self, x: f32, y: f32) {
        let Some((from_x, from_y)) = self.grip else {
            return;
        };
        let (dx, dy) = (x - from_x, y - from_y);
        let distance = dx.hypot(dy);
        // Cuanto más se jala, menos avanza.
        let share = if distance > f32::EPSILON {
            MAX_PULL * (1.0 - (-distance / RESISTANCE).exp()) / distance
        } else {
            0.0
        };
        (self.x, self.y) = (Glide::at(dx * share), Glide::at(dy * share));
    }

    /// Se suelta.
    pub fn release(&mut self) {
        self.grip = None;
        self.swell.release();
        self.x.set_target(0.0);
        self.y.set_target(0.0);
    }

    /// `true` mientras se mantiene pulsado.
    pub fn is_held(&self) -> bool {
        self.grip.is_some()
    }

    /// Cuánto está hinchado, de 0 a 1.
    pub fn lift(&self) -> f32 {
        self.swell.lift()
    }

    /// Cuánto se ha apartado de su sitio.
    pub fn pull(&self) -> (f32, f32) {
        (self.x.value(), self.y.value())
    }

    /// Avanza `seconds`; `true` mientras siga cambiando.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let seconds = (seconds * RETURN_SPEED).min(0.05);
        let x = self.x.tick(seconds);
        let y = self.y.tick(seconds);
        self.swell.tick(seconds / RETURN_SPEED) || x || y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_back_without_bouncing() {
        let mut press = ToolbarPress::default();
        press.press(0.0, 0.0);
        press.drag(80.0, 0.0);
        assert!(press.pull().0 > 5.0);
        press.release();
        for _ in 0..300 {
            press.tick(1.0 / 60.0);
            assert!(press.pull().0 >= -0.01);
        }
        assert!(press.pull().0.abs() < 0.5 && press.lift() == 0.0);
    }
}

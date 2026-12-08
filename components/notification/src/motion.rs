//! Entrar por la derecha, esperar, jalarla e irse. Nada rebota.

use dokka_liquid::Glide;

use crate::NOTIFICATION_WIDTH;

/// Lo que recorre para quedar fuera de la vista.
const AWAY: f32 = NOTIFICATION_WIDTH + 40.0;
/// Jalada hacia la derecha a partir de la cual se descarta.
const DISMISS: f32 = 80.0;
/// Hacia la izquierda cede poco.
const RESISTANCE: f32 = 0.14;
/// Un movimiento menor que esto sigue siendo un clic.
const CLICK: f32 = 4.0;
const SPEED: f32 = 1.25;
/// `Glide` se detiene cerca de su meta en unidades grandes.
const FULL: f32 = 100.0;

/// El movimiento de una notificación.
#[derive(Debug, Clone, Copy)]
pub struct NotificationMotion {
    offset: Glide,
    reveal: Glide,
    /// Dónde se agarró.
    held: Option<f32>,
    pulled: bool,
    hovered: bool,
    leaving: bool,
    thrown: bool,
    /// Segundos que le quedan; sin ellos espera a que la cierren.
    lifetime: Option<f32>,
}

impl NotificationMotion {
    /// Llega desde fuera. Con `lifetime` es temporal y se va sola.
    pub fn arrive(lifetime: Option<f32>) -> Self {
        let mut offset = Glide::at(AWAY);
        offset.set_target(0.0);
        Self {
            offset,
            reveal: Glide::at(0.0),
            held: None,
            pulled: false,
            hovered: false,
            leaving: false,
            thrown: false,
            lifetime,
        }
    }

    /// En su sitio desde el principio, con su cuenta si es temporal.
    pub fn in_place(lifetime: Option<f32>) -> Self {
        let mut motion = Self::arrive(lifetime);
        motion.offset = Glide::at(0.0);
        motion
    }

    /// Ya en su sitio, sin entrar.
    pub fn resting() -> Self {
        Self::in_place(None)
    }

    /// Con el cursor encima salen sus botones y no se va.
    pub fn hover(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.reveal.set_target(if hovered { FULL } else { 0.0 });
    }

    /// Sale por la derecha.
    pub fn leave(&mut self) {
        self.leaving = true;
        self.held = None;
        self.offset.set_target(AWAY);
    }

    pub fn press(&mut self, x: f32) {
        self.held = Some(x - self.offset.value());
        self.pulled = false;
    }

    pub fn drag(&mut self, x: f32) {
        let Some(grip) = self.held else { return };
        let to = x - grip;
        self.pulled |= to.abs() > CLICK;
        let to = if to < 0.0 { to * RESISTANCE } else { to };
        self.offset = Glide::at(to);
    }

    /// Al soltar: `true` si fue un clic y no un tirón.
    pub fn release(&mut self) -> bool {
        if self.held.take().is_none() {
            return false;
        }
        if self.offset.value() > DISMISS {
            self.thrown = true;
            self.leave();
        } else {
            self.offset.set_target(0.0);
        }
        !self.pulled
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    pub fn is_leaving(&self) -> bool {
        self.leaving
    }

    /// Se va porque la jalaron fuera.
    pub fn is_thrown(&self) -> bool {
        self.thrown
    }

    /// Ya salió del todo: se puede quitar.
    pub fn is_gone(&self) -> bool {
        self.leaving && self.offset.value() >= AWAY - 1.0
    }

    /// Lo que está corrida hacia la derecha.
    pub fn offset(&self) -> f32 {
        self.offset.value()
    }

    /// Cuánto se han asomado sus botones, de 0 a 1.
    pub fn reveal(&self) -> f32 {
        self.reveal.value() / FULL
    }

    /// Avanza `seconds`; `true` mientras se mueva o esté contando para irse.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let mut waiting = false;
        if !self.leaving
            && let Some(left) = self.lifetime
        {
            if !self.hovered && self.held.is_none() {
                let left = left - seconds;
                self.lifetime = Some(left);
                if left <= 0.0 {
                    self.leave();
                }
            }
            waiting = !self.hovered;
        }
        let moving = self.held.is_none() && self.offset.tick(seconds * SPEED);
        let revealing = self.reveal.tick(seconds * SPEED * 1.4);
        moving || revealing || waiting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(motion: &mut NotificationMotion, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            motion.tick(1.0 / 60.0);
            assert!(motion.offset() >= -0.01 || motion.is_held());
        }
    }

    #[test]
    fn a_temporary_one_leaves_by_itself_unless_hovered() {
        let mut motion = NotificationMotion::arrive(Some(1.0));
        motion.hover(true);
        run(&mut motion, 3.0);
        assert!(!motion.is_leaving());
        motion.hover(false);
        run(&mut motion, 3.0);
        assert!(motion.is_gone());
    }

    #[test]
    fn a_long_pull_dismisses_and_a_short_one_returns() {
        let mut motion = NotificationMotion::resting();
        motion.press(10.0);
        motion.drag(50.0);
        assert!(!motion.release());
        run(&mut motion, 2.0);
        assert_eq!(motion.offset(), 0.0);
        motion.press(10.0);
        motion.drag(140.0);
        motion.release();
        run(&mut motion, 2.0);
        assert!(motion.is_gone());
    }
}

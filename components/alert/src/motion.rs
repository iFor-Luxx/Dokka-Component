//! Aparecer creciendo un poco, irse y sacudirse. Nada rebota.

use dokka_liquid::Glide;

/// `Glide` se detiene cerca de su meta en unidades grandes.
const FULL: f32 = 100.0;
const SPEED: f32 = 1.8;
/// Tamaño del que parte al abrirse y al que se encoge al irse.
const FROM: f32 = 0.9;
const TO: f32 = 0.96;
/// La sacudida: cuánto dura, cuánto se aparta y a qué ritmo.
const SHAKE: f32 = 0.45;
const SWING: f32 = 12.0;
const BEAT: f32 = 42.0;

/// El movimiento de una alerta.
#[derive(Debug, Clone, Copy)]
pub struct AlertMotion {
    shown: Glide,
    closing: bool,
    shaken: f32,
}

impl AlertMotion {
    pub fn open() -> Self {
        let mut shown = Glide::at(0.0);
        shown.set_target(FULL);
        Self {
            shown,
            closing: false,
            shaken: SHAKE,
        }
    }

    pub fn close(&mut self) {
        self.closing = true;
        self.shown.set_target(0.0);
    }

    /// Dice que no, como al fallar una contraseña.
    pub fn shake(&mut self) {
        self.shaken = 0.0;
    }

    pub fn is_closing(&self) -> bool {
        self.closing
    }

    pub fn is_gone(&self) -> bool {
        self.closing && self.shown.value() <= 0.5
    }

    /// Opacidad de la alerta y del oscurecido.
    pub fn opacity(&self) -> f32 {
        (self.shown.value() / FULL).clamp(0.0, 1.0)
    }

    pub fn scale(&self) -> f32 {
        let from = if self.closing { TO } else { FROM };
        from + (1.0 - from) * self.opacity()
    }

    /// Cuánto está apartada a los lados.
    pub fn shift(&self) -> f32 {
        let left = 1.0 - (self.shaken / SHAKE).min(1.0);
        (self.shaken * BEAT).sin() * SWING * left
    }

    /// Avanza `seconds`; `true` mientras se mueva.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let shaking = self.shaken < SHAKE;
        self.shaken = (self.shaken + seconds).min(SHAKE);
        let moving = self.shown.tick(seconds * SPEED);
        moving || shaking
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(motion: &mut AlertMotion, frames: usize) {
        for _ in 0..frames {
            motion.tick(1.0 / 60.0);
            assert!(motion.scale() <= 1.0);
        }
    }

    #[test]
    fn it_grows_without_passing_its_size_and_shakes_back_to_place() {
        let mut motion = AlertMotion::open();
        run(&mut motion, 90);
        motion.shake();
        run(&mut motion, 1);
        assert!(motion.shift().abs() > 1.0);
        run(&mut motion, 60);
        assert_eq!(motion.shift(), 0.0);
        motion.close();
        run(&mut motion, 90);
        assert!(motion.is_gone());
    }
}

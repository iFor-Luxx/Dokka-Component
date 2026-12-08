//! Entrada alternativa: la notificación brota en su sitio y se va allí mismo.
//!
//! Medidas trasladadas de `glass-toast.tsx`, de liquid-glass (MIT,
//! Copyright (c) 2026 Bilal Abdullah Gürşen, github.com/bilalgursen/liquid-glass).

/// Espera a que el fondo empiece a recogerse, en segundos.
const WAIT: f32 = 0.228;
/// Tamaño del que parte.
const FROM: f32 = 0.8;
/// El muelle: se pasa apenas un 2 % de su tamaño.
const OMEGA: f32 = 16.0;
const ZETA: f32 = 0.6;
const FADE_IN: f32 = 0.2;
/// Al irse: en `LEAVE` el texto se desenfoca y el cristal crece un poco.
const LEAVE: f32 = 0.15;
const LEAVE_BLUR: f32 = 10.0;
const LEAVE_SCALE: f32 = 1.03;
/// Para entonces el muelle ya está quieto.
const SETTLED: f32 = 0.9;

/// El tamaño, la opacidad y el desenfoque de una notificación que brota.
#[derive(Debug, Clone, Copy, Default)]
pub struct NotificationBloom {
    age: f32,
    leaving: f32,
}

fn ease_out(t: f32) -> f32 {
    let left = 1.0 - t.clamp(0.0, 1.0);
    1.0 - left * left
}

impl NotificationBloom {
    /// Avanza `seconds`; `true` mientras cambie.
    pub fn tick(&mut self, seconds: f32, leaving: bool) -> bool {
        let moving = self.age < SETTLED || (leaving && self.leaving < LEAVE);
        self.age = (self.age + seconds).min(SETTLED);
        if leaving {
            self.leaving = (self.leaving + seconds).min(LEAVE);
        }
        moving
    }

    pub fn scale(&self) -> f32 {
        let time = (self.age - WAIT).max(0.0);
        let damped = OMEGA * (1.0 - ZETA * ZETA).sqrt();
        let swing = (damped * time).cos() + ZETA * OMEGA / damped * (damped * time).sin();
        let spring = 1.0 - (-ZETA * OMEGA * time).exp() * swing;
        let size = FROM + (1.0 - FROM) * spring;
        size * (1.0 + (LEAVE_SCALE - 1.0) * ease_out(self.leaving / LEAVE))
    }

    pub fn opacity(&self) -> f32 {
        ease_out((self.age - WAIT) / FADE_IN) * (1.0 - ease_out(self.leaving / LEAVE))
    }

    /// Desenfoque del contenido, en píxeles lógicos.
    pub fn blur(&self) -> f32 {
        LEAVE_BLUR * ease_out(self.leaving / LEAVE)
    }

    pub fn is_gone(&self) -> bool {
        self.leaving >= LEAVE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_grows_into_place_and_fades_out() {
        let mut bloom = NotificationBloom::default();
        assert_eq!(bloom.opacity(), 0.0);
        for _ in 0..90 {
            bloom.tick(1.0 / 60.0, false);
            assert!(bloom.scale() < 1.03);
        }
        assert!((bloom.scale() - 1.0).abs() < 0.001);
        for _ in 0..20 {
            bloom.tick(1.0 / 60.0, true);
        }
        assert!(bloom.is_gone() && bloom.opacity() == 0.0);
    }
}

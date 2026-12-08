//! El fondo se recoge hacia donde va a salir la notificación, se suelta y sale
//! una onda. Aquí solo está la matemática; quien pinta mueve sus píxeles.
//!
//! Trasladado de `glass-gather.ts`, de liquid-glass (MIT, Copyright (c) 2026
//! Bilal Abdullah Gürşen, github.com/bilalgursen/liquid-glass), que a su vez
//! parte de GlimmScope, de glimm (MIT, Noman Ijaz, glimm.dev).
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions: The above copyright
//! notice and this permission notice shall be included in all copies or
//! substantial portions of the Software. THE SOFTWARE IS PROVIDED "AS IS",
//! WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED.

/// La longitud con la que se mide el efecto.
const SPAN: f32 = 420.0;
/// Hasta dónde llega desde el punto, en píxeles lógicos.
pub const NOTIFICATION_RIPPLE_REACH: f32 = SPAN * 1.15;
const SCALE: f32 = SPAN / 600.0;
/// Tiempos, en segundos: antes de empezar, recogerse, soltar y correr la onda.
const LEAD: f32 = 0.048;
const IN: f32 = 0.36;
const RELEASE: f32 = 0.22;
const RUN: f32 = 1.1;
const PULL: f32 = 0.16;
const FALLOFF: f32 = 0.45;
const HAZE: f32 = 40.0;
const CREST: f32 = 22.0;
const TROUGH: f32 = 8.0;
const WAKE: f32 = 14.0;
const SPLIT: f32 = 2.0;
const PEEK: f32 = 0.08;
const TIGHT: f32 = 28.0;

fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// El efecto desde que empieza.
#[derive(Debug, Clone, Copy, Default)]
pub struct NotificationRipple {
    age: f32,
}

/// Cómo está en un fotograma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotificationRippleFrame {
    gather: f32,
    front: f32,
    ring: f32,
}

/// Qué se pinta en un punto.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NotificationRippleSample {
    /// De dónde se lee el fondo, respecto al propio punto.
    pub shift: (f32, f32),
    /// Radio del desenfoque.
    pub blur: f32,
    /// Opacidad de lo movido sobre el fondo quieto.
    pub shown: f32,
    /// Separación de los colores en la cresta, en la dirección de la onda.
    pub split: (f32, f32),
}

impl NotificationRipple {
    /// Avanza `seconds`; `true` mientras dure.
    pub fn tick(&mut self, seconds: f32) -> bool {
        self.age += seconds;
        self.age < LEAD + IN + RUN
    }

    /// Nada antes de empezar ni al terminar.
    pub fn frame(&self) -> Option<NotificationRippleFrame> {
        let time = self.age - LEAD;
        if !(0.0..IN + RUN).contains(&time) {
            return None;
        }
        if time < IN {
            let along = time / IN;
            return Some(NotificationRippleFrame {
                gather: smooth(0.0, 1.0, along) * along,
                front: 0.0,
                ring: 0.0,
            });
        }
        let since = time - IN;
        let k = since / RUN;
        let let_go = (1.0 - since / RELEASE).max(0.0);
        let run = PEEK + (1.0 - PEEK) * (1.0 - (1.0 - k).powf(2.4));
        Some(NotificationRippleFrame {
            gather: let_go * let_go,
            front: run * NOTIFICATION_RIPPLE_REACH,
            ring: (1.0 - k).powf(1.2) * smooth(0.0, 0.14, since) * smooth(0.0, 0.12, since),
        })
    }
}

impl NotificationRippleFrame {
    /// El punto a (`dx`, `dy`) del centro.
    pub fn at(&self, dx: f32, dy: f32) -> NotificationRippleSample {
        let reach = NOTIFICATION_RIPPLE_REACH;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance >= reach {
            return NotificationRippleSample::default();
        }
        let (ux, uy) = if distance > 0.001 {
            (dx / distance, dy / distance)
        } else {
            (0.0, 0.0)
        };
        let within = 1.0 - smooth(0.6 * reach, reach, distance);
        let near = (-distance / (FALLOFF * SPAN)).exp();
        let pull = self.gather * PULL * near;
        let (mut x, mut y) = (dx * pull, dy * pull);
        let mut blur =
            self.gather * HAZE * SCALE * near * near * smooth(48.0, 48.0 + 0.22 * SPAN, distance);
        let mut split = 0.0;
        if self.ring > 0.0 {
            let width = 0.5 * reach / TIGHT.sqrt();
            let u = (distance - self.front) / width;
            let crest = (-u * u).exp();
            let trough = (-((u + 2.6) / 1.4).powi(2)).exp();
            let push = (crest * CREST - trough * TROUGH) * self.ring * SCALE;
            x -= ux * push;
            y -= uy * push;
            blur += WAKE * SCALE * self.ring * (-((u * 0.5 + 0.2) / 0.9).powi(2)).exp();
            split = crest * self.ring * SPLIT * SCALE * within;
        }
        let (x, y, blur) = (x * within, y * within, blur * within);
        NotificationRippleSample {
            shift: (x, y),
            blur,
            shown: smooth(0.2, 1.2, (x * x + y * y).sqrt() + blur),
            split: (ux * split, uy * split),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_pulls_in_then_runs_out_and_ends() {
        let mut ripple = NotificationRipple::default();
        ripple.tick(0.4);
        let pulled = ripple.frame().map(|frame| frame.at(150.0, 0.0));
        assert!(pulled.is_some_and(|s| s.shift.0 > 4.0 && s.shown > 0.9));
        assert!(!ripple.tick(1.2));
        assert_eq!(ripple.frame(), None);
    }
}

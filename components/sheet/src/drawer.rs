//! La hoja que sube desde abajo, como en iPhone y iPad: se jala de su barrita
//! hacia arriba para ver más y hacia abajo para cerrarla. Nada rebota.

use dokka_liquid::Glide;

const SPEED: f32 = 1.8;
/// Por debajo de esta parte de su alto de reposo, al soltarla se cierra.
const KEEP: f32 = 0.65;
/// Un tirón así de rápido (píxeles en un movimiento) manda sobre la posición.
const FLICK: f32 = 16.0;
/// Lo que cede al jalar más allá de su alto completo.
const GIVE: f32 = 0.2;

/// Cuánto asoma la hoja y entre qué alturas descansa.
#[derive(Debug, Clone, Copy)]
pub struct SheetDrawer {
    /// Píxeles visibles desde el borde de abajo.
    seen: Glide,
    rest: f32,
    full: f32,
    /// Dónde se agarró, cuánto asomaba y el último movimiento.
    grab: Option<(f32, f32, f32, f32)>,
    closing: bool,
}

impl SheetDrawer {
    /// Sube hasta `rest`; jalándola llega a `full`.
    pub fn open(rest: f32, full: f32) -> Self {
        let mut seen = Glide::at(0.0);
        seen.set_target(rest);
        Self {
            seen,
            rest,
            full: full.max(rest),
            grab: None,
            closing: false,
        }
    }

    pub fn press(&mut self, y: f32) {
        if !self.closing {
            self.grab = Some((y, self.seen.value(), y, 0.0));
        }
    }

    pub fn drag(&mut self, y: f32) {
        if let Some((from, seen, last, _)) = self.grab {
            let mut now = seen + from - y;
            if now > self.full {
                now = self.full + (now - self.full) * GIVE;
            }
            self.seen = Glide::at(now.max(0.0));
            self.grab = Some((from, seen, y, y - last));
        }
    }

    /// Suelta: va a la altura que toque o se cierra.
    pub fn release(&mut self) {
        let Some((_, _, _, step)) = self.grab.take() else {
            return;
        };
        let seen = self.seen.value();
        let target = if step > FLICK {
            if seen > self.rest { self.rest } else { 0.0 }
        } else if step < -FLICK {
            self.full
        } else if seen < self.rest * KEEP {
            0.0
        } else if seen > (self.rest + self.full) / 2.0 {
            self.full
        } else {
            self.rest
        };
        self.closing = target == 0.0;
        self.seen.set_target(target);
    }

    pub fn close(&mut self) {
        self.grab = None;
        self.closing = true;
        self.seen.set_target(0.0);
    }

    pub fn is_held(&self) -> bool {
        self.grab.is_some()
    }

    pub fn is_closing(&self) -> bool {
        self.closing
    }

    pub fn is_gone(&self) -> bool {
        self.closing && self.seen.value() <= 0.5
    }

    /// Alto de la hoja: nunca menos que el de reposo.
    pub fn height(&self) -> f32 {
        self.seen.value().max(self.rest)
    }

    /// Cuánto está hundida bajo su sitio.
    pub fn sunk(&self) -> f32 {
        (self.rest - self.seen.value()).max(0.0)
    }

    /// Opacidad del oscurecido.
    pub fn opacity(&self) -> f32 {
        (self.seen.value() / self.rest.max(1.0)).clamp(0.0, 1.0)
    }

    /// Avanza `seconds`; `true` mientras se mueva sola.
    pub fn tick(&mut self, seconds: f32) -> bool {
        self.grab.is_none() && self.seen.tick(seconds * SPEED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(drawer: &mut SheetDrawer) {
        for _ in 0..120 {
            drawer.tick(1.0 / 60.0);
        }
    }

    fn pull(drawer: &mut SheetDrawer, to: f32) {
        drawer.press(0.0);
        for step in 1..=20 {
            drawer.drag(to * step as f32 / 20.0);
        }
        drawer.release();
        run(drawer);
    }

    #[test]
    fn it_grows_when_pulled_up_and_closes_when_pulled_down() {
        let mut drawer = SheetDrawer::open(200.0, 300.0);
        run(&mut drawer);
        pull(&mut drawer, -90.0);
        assert!((drawer.height() - 300.0).abs() < 1.0);
        pull(&mut drawer, 90.0);
        assert!((drawer.height() - 200.0).abs() < 1.0);
        pull(&mut drawer, 120.0);
        assert!(drawer.is_gone());
    }
}

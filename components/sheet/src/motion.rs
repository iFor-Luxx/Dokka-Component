//! La hoja baja desde arriba mientras aparece, sube al irse y cambia de alto
//! frenando. Nada rebota.

use dokka_liquid::Glide;

/// `Glide` se detiene cerca de su meta en unidades grandes.
const FULL: f32 = 100.0;
const SPEED: f32 = 1.8;
/// Desde dónde baja y con qué tamaño empieza.
const DROP: f32 = 22.0;
const FROM: f32 = 0.96;

/// El movimiento de una hoja.
#[derive(Debug, Clone, Copy)]
pub struct SheetMotion {
    shown: Glide,
    height: Glide,
    closing: bool,
}

impl SheetMotion {
    /// Se abre ya con su alto.
    pub fn open(height: f32) -> Self {
        let mut shown = Glide::at(0.0);
        shown.set_target(FULL);
        Self {
            shown,
            height: Glide::at(height),
            closing: false,
        }
    }

    /// El contenido cambió: va hacia el nuevo alto.
    pub fn resize(&mut self, height: f32) {
        self.height.set_target(height);
    }

    pub fn close(&mut self) {
        self.closing = true;
        self.shown.set_target(0.0);
    }

    pub fn is_closing(&self) -> bool {
        self.closing
    }

    pub fn is_gone(&self) -> bool {
        self.closing && self.shown.value() <= 0.5
    }

    /// Opacidad de la hoja y del oscurecido.
    pub fn opacity(&self) -> f32 {
        (self.shown.value() / FULL).clamp(0.0, 1.0)
    }

    pub fn scale(&self) -> f32 {
        FROM + (1.0 - FROM) * self.opacity()
    }

    /// Cuánto está por encima de su sitio (negativo).
    pub fn offset(&self) -> f32 {
        -(1.0 - self.opacity()) * DROP
    }

    pub fn height(&self) -> f32 {
        self.height.value()
    }

    /// Avanza `seconds`; `true` mientras se mueva.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let shown = self.shown.tick(seconds * SPEED);
        let height = self.height.tick(seconds * SPEED);
        shown || height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(motion: &mut SheetMotion, frames: usize) {
        for _ in 0..frames {
            motion.tick(1.0 / 60.0);
            assert!(motion.offset() <= 0.0);
        }
    }

    #[test]
    fn it_comes_down_grows_and_leaves() {
        let mut motion = SheetMotion::open(200.0);
        run(&mut motion, 90);
        assert!(motion.offset() > -1.0);
        motion.resize(260.0);
        run(&mut motion, 90);
        assert!((motion.height() - 260.0).abs() < 1.0);
        motion.close();
        run(&mut motion, 90);
        assert!(motion.is_gone());
    }
}

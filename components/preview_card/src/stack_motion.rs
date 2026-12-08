//! El movimiento de la tarjeta agrupada: brota desde el icono creciendo y
//! pasando de borrosa a nítida, se desliza al cambiar de icono o de ventana y se
//! recoge igual al irse, más rápido todavía. Ágil y siempre sin rebote.

use dokka_liquid::Glide;

/// `Glide` trabaja en unidades como píxeles: una página o la apertura son 100.
const UNIT: f32 = 100.0;
/// Cuánto más rápido que `Glide` a su paso normal: abrir ronda los 0,3 s y
/// cerrar los 0,2 s.
const OPENING_SPEED: f32 = 2.5;
const CLOSING_SPEED: f32 = 3.6;
const SLIDING_SPEED: f32 = 2.0;

/// Avanza `seconds` en pasos que `Glide` no recorte.
fn advance(glide: &mut Glide, seconds: f32) -> bool {
    let mut left = seconds;
    let mut moving = glide.tick(left.min(0.05));
    while left > 0.05 {
        left -= 0.05;
        moving = glide.tick(left.min(0.05));
    }
    moving
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StackMotion {
    open: Glide,
    center: Glide,
    page: Glide,
    shown: bool,
}

impl Default for StackMotion {
    fn default() -> Self {
        Self {
            open: Glide::at(0.0),
            center: Glide::at(0.0),
            page: Glide::at(0.0),
            shown: false,
        }
    }
}

impl StackMotion {
    /// Abre sobre `center_x` en la página `page`. Si ya estaba abierta, viaja
    /// hasta allí.
    pub fn open(&mut self, center_x: f32, page: usize) {
        if self.is_visible() {
            self.center.set_target(center_x);
        } else {
            self.center = Glide::at(center_x);
        }
        self.page = Glide::at(page as f32 * UNIT);
        self.open.set_target(UNIT);
        self.shown = true;
    }

    pub fn close(&mut self) {
        self.shown = false;
        self.open.set_target(0.0);
    }

    /// Pasa a la ventana `page`.
    pub fn go(&mut self, page: usize) {
        self.page.set_target(page as f32 * UNIT);
    }

    /// `true` si está abierta o abriéndose.
    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// `true` mientras quede algo que pintar.
    pub fn is_visible(&self) -> bool {
        self.shown || self.progress() > 0.01
    }

    /// De 0 (en el icono) a 1 (abierta).
    pub fn progress(&self) -> f32 {
        self.open.value() / UNIT
    }

    pub fn center_x(&self) -> f32 {
        self.center.value()
    }

    /// Página a la vista, con decimales mientras se pasa.
    pub fn page(&self) -> f32 {
        self.page.value() / UNIT
    }

    /// Escala desde el icono.
    pub fn scale(&self) -> f32 {
        0.7 + 0.3 * self.progress()
    }

    pub fn opacity(&self) -> f32 {
        (self.progress() * 1.4).min(1.0)
    }

    /// Desenfoque de toda la tarjeta mientras crece.
    pub fn blur(&self) -> f32 {
        4.0 * (1.0 - self.progress()).max(0.0)
    }

    /// Avanza `seconds`; `true` mientras siga moviéndose.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let speed = if self.shown {
            OPENING_SPEED
        } else {
            CLOSING_SPEED
        };
        let opening = advance(&mut self.open, seconds * speed);
        let travelling = advance(&mut self.center, seconds * SLIDING_SPEED);
        let paging = advance(&mut self.page, seconds * SLIDING_SPEED);
        opening || travelling || paging
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rest(motion: &mut StackMotion) {
        assert!((0..300).any(|_| !motion.tick(1.0 / 60.0)));
    }

    #[test]
    fn opens_pages_and_closes() {
        let mut motion = StackMotion::default();
        motion.open(100.0, 0);
        rest(&mut motion);
        assert_eq!((motion.progress(), motion.center_x()), (1.0, 100.0));
        motion.go(2);
        rest(&mut motion);
        assert_eq!(motion.page(), 2.0);
        motion.close();
        rest(&mut motion);
        assert!(!motion.is_visible());
    }
}

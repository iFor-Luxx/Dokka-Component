//! El movimiento de una columna. Las posiciones se miden en filas.

use crate::view::WHEEL_ROW;

/// Cuánto se deja estirar pasado el final.
const RUBBER: f32 = 0.35;
/// Segundos de inercia que se suman al soltar para elegir dónde caer.
const FLING: f32 = 0.22;
/// Rapidez con la que se asienta, sin rebotar.
const STIFFNESS: f32 = 11.0;
/// Recorrido por debajo del cual soltar cuenta como un toque.
const TAP_ROWS: f32 = 0.15;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    from_y: f32,
    from: f32,
    last: f32,
    moved: bool,
}

/// Estado de una columna. La app guarda uno por columna.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wheel {
    /// Con `true` salta a la opción sin girar.
    pub reduced_motion: bool,
    position: f32,
    velocity: f32,
    target: f32,
    len: u16,
    loops: bool,
    drag: Option<Drag>,
}

impl Wheel {
    /// Columna de `len` opciones; con `loops`, tras la última vuelve la primera.
    pub fn new(len: usize, loops: bool, index: usize) -> Self {
        let at = index.min(len.saturating_sub(1)) as f32;
        Self {
            position: at,
            target: at,
            len: len as u16,
            loops,
            ..Self::default()
        }
    }

    pub fn len(&self) -> usize {
        usize::from(self.len)
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn loops(&self) -> bool {
        self.loops
    }

    /// Dónde está dibujada ahora.
    pub fn position(&self) -> f32 {
        self.position
    }

    /// Opción elegida: en la que está o va a caer.
    pub fn index(&self) -> usize {
        if self.len == 0 {
            return 0;
        }
        (self.target.round() as i32).rem_euclid(i32::from(self.len)) as usize
    }

    /// Cambia el número de opciones, como los días de un mes.
    pub fn resize(&mut self, len: usize) {
        if len == self.len() {
            return;
        }
        let at = self.index().min(len.saturating_sub(1)) as f32;
        self.len = len as u16;
        (self.position, self.target, self.velocity) = (at, at, 0.0);
    }

    fn clamp(&self, row: f32) -> f32 {
        if self.loops {
            row
        } else {
            row.clamp(0.0, f32::from(self.len.saturating_sub(1)))
        }
    }

    /// Gira `rows` opciones.
    pub fn step(&mut self, rows: i32) {
        self.target = self.clamp(self.target.round() + rows as f32);
    }

    /// Se pulsa a la altura `y`.
    pub fn press(&mut self, y: f32) {
        self.velocity = 0.0;
        self.drag = Some(Drag {
            from_y: y,
            from: self.position,
            last: self.position,
            moved: false,
        });
    }

    pub fn drag(&mut self, y: f32) {
        let Some(mut drag) = self.drag else {
            return;
        };
        let wanted = drag.from - (y - drag.from_y) / WHEEL_ROW;
        let allowed = self.clamp(wanted);
        self.position = allowed + (wanted - allowed) * RUBBER;
        drag.moved |= (self.position - drag.from).abs() > TAP_ROWS;
        self.drag = Some(drag);
        self.target = self.clamp(self.position.round());
    }

    /// Se suelta. `offset` son las filas desde el centro hasta el cursor: un
    /// toque sin arrastrar gira hasta la opción tocada.
    pub fn release(&mut self, offset: f32) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        if drag.moved {
            self.target = self.clamp((self.position + self.velocity * FLING).round());
        } else {
            self.step(offset.round() as i32);
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Avanza el tiempo. `true` mientras haga falta otro fotograma.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let seconds = seconds.clamp(0.0, 0.05);
        if let Some(drag) = &mut self.drag {
            if seconds > 0.0 {
                let now = (self.position - drag.last) / seconds;
                self.velocity = (self.velocity + now) / 2.0;
                drag.last = self.position;
            }
            return true;
        }
        let offset = self.position - self.target;
        let decay = (-STIFFNESS * seconds).exp();
        let momentum = self.velocity + STIFFNESS * offset;
        self.position = self.target + (offset + momentum * seconds) * decay;
        self.velocity = (self.velocity - STIFFNESS * momentum * seconds) * decay;
        let arrived = (self.position - self.target).abs() < 0.005 && self.velocity.abs() < 0.05;
        if arrived || self.reduced_motion {
            (self.position, self.velocity) = (self.target, 0.0);
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(wheel: &mut Wheel) {
        for _ in 0..600 {
            wheel.tick(1.0 / 60.0);
        }
    }

    #[test]
    fn a_flick_lands_exactly_on_an_entry() {
        let mut wheel = Wheel::new(60, true, 0);
        wheel.press(100.0);
        for frame in 1..6 {
            wheel.drag(100.0 - frame as f32 * 20.0);
            wheel.tick(1.0 / 60.0);
        }
        wheel.release(0.0);
        settle(&mut wheel);
        assert_eq!(wheel.position(), wheel.position().round());
        assert!(wheel.index() > 3);
    }

    #[test]
    fn ends_stretch_and_come_back() {
        let mut wheel = Wheel::new(10, false, 0);
        wheel.press(0.0);
        wheel.drag(300.0);
        assert!(wheel.position() < 0.0);
        wheel.release(0.0);
        settle(&mut wheel);
        assert_eq!((wheel.position(), wheel.index()), (0.0, 0));
    }

    #[test]
    fn a_tap_turns_to_the_touched_entry() {
        let mut wheel = Wheel::new(12, true, 0);
        wheel.press(0.0);
        wheel.release(-1.0);
        settle(&mut wheel);
        assert_eq!(wheel.index(), 11);
    }
}

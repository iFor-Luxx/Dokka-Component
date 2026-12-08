//! Mantener pulsado repite el paso, cada vez más deprisa.

use crate::StepperSide;

/// Cuánto se espera antes de empezar a repetir.
const WAIT: f32 = 0.45;
const SLOW: f32 = 0.14;
const FAST: f32 = 0.04;

#[derive(Debug, Clone, Copy, Default)]
pub struct StepperHold {
    side: Option<StepperSide>,
    left: f32,
    every: f32,
}

impl StepperHold {
    /// Empieza a mantener `side`. El primer paso lo das tú al pulsar.
    pub fn press(&mut self, side: StepperSide) {
        *self = Self {
            side: Some(side),
            left: WAIT,
            every: SLOW,
        };
    }

    pub fn release(&mut self) {
        self.side = None;
    }

    /// El lado que se mantiene.
    pub fn side(&self) -> Option<StepperSide> {
        self.side
    }

    /// Avanza el tiempo y dice cuántos pasos tocan.
    pub fn tick(&mut self, seconds: f32) -> usize {
        if self.side.is_none() {
            return 0;
        }
        self.left -= seconds;
        let mut steps = 0;
        while self.left <= 0.0 {
            steps += 1;
            self.left += self.every;
            self.every = (self.every * 0.88).max(FAST);
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_and_then_repeats() {
        let mut hold = StepperHold::default();
        hold.press(StepperSide::Increase);
        assert_eq!(hold.tick(0.4), 0);
        assert_eq!(hold.tick(0.06), 1);
        assert!(hold.tick(1.0) > 7);
        hold.release();
        assert_eq!(hold.tick(1.0), 0);
    }
}

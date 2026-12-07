//! El resorte de la lupa, igual que el de la app: llega sin pasarse.

/// Frecuencia angular: a más valor, más rápido.
const STIFFNESS: f32 = 28.0;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Spring {
    value: f32,
    velocity: f32,
    target: f32,
}

impl Spring {
    pub(crate) fn value(&self) -> f32 {
        self.value
    }

    pub(crate) fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub(crate) fn is_settled(&self) -> bool {
        self.value == self.target && self.velocity == 0.0
    }

    /// Solución exacta: no depende de los fotogramas por segundo.
    pub(crate) fn advance(&mut self, seconds: f32) {
        let offset = self.value - self.target;
        let decay = (-STIFFNESS * seconds).exp();
        let momentum = self.velocity + STIFFNESS * offset;
        let next = (offset + momentum * seconds) * decay;
        self.velocity = (self.velocity - STIFFNESS * momentum * seconds) * decay;
        self.value = self.target + next;
        if next.abs() < 0.001 && self.velocity.abs() < 0.01 {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }
}

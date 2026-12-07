//! Cambiar la fecha: pasos, teclado y repetición al mantener una flecha.
//! `values` es siempre día, mes, año (dos cifras), hora y minuto.

/// Menor y mayor valor de cada campo; el día depende además del mes.
const LIMITS: [(u16, u16); 5] = [(1, 31), (1, 12), (0, 99), (0, 23), (0, 59)];
const DAY: usize = 0;
/// Espera antes de repetir al mantener una flecha, y ritmo de la repetición.
const REPEAT_AFTER: f32 = 0.4;
const REPEAT_EVERY: f32 = 0.08;

/// Menor y mayor valor que admite ahora el campo.
fn limits(values: &[u16; 5], field: usize) -> (u16, u16) {
    let (low, high) = LIMITS.get(field).copied().unwrap_or((0, 0));
    if field != DAY {
        return (low, high);
    }
    let [_, month, year, ..] = *values;
    let days = match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 => 29,
        2 => 28,
        _ => high,
    };
    (low, days)
}

/// Pone el valor y ajusta el día si el mes nuevo es más corto.
fn set(values: &mut [u16; 5], field: usize, value: u16) {
    if let Some(slot) = values.get_mut(field) {
        *slot = value;
    }
    let (_, days) = limits(values, DAY);
    values[DAY] = values[DAY].min(days);
}

/// Suma o resta uno al campo; al pasar de un extremo se vuelve por el otro.
pub fn date_stepper_step(mut values: [u16; 5], field: usize, step: i8) -> [u16; 5] {
    let (low, high) = limits(&values, field);
    let Some(value) = values.get(field).copied() else {
        return values;
    };
    let next = match step {
        1.. if value >= high => low,
        1.. => value + 1,
        _ if value <= low => high,
        _ => value - 1,
    };
    set(&mut values, field, next);
    values
}

/// Estado de la edición. La app guarda uno.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DateEditor {
    /// Campo elegido, de 0 (día) a 4 (minuto).
    pub field: usize,
    /// Primera cifra escrita, a la espera de la segunda.
    typed: Option<u16>,
    /// Flecha que se mantiene y lo que falta para repetir.
    held: Option<(i8, f32)>,
}

impl DateEditor {
    /// Elige el campo.
    pub fn select(&mut self, field: usize) {
        self.field = field.min(LIMITS.len() - 1);
        self.typed = None;
    }

    /// Se pulsa una flecha: da un paso y, si se mantiene, `tick` lo repite.
    pub fn press(&mut self, values: &mut [u16; 5], step: i8) {
        self.typed = None;
        self.held = Some((step, REPEAT_AFTER));
        *values = date_stepper_step(*values, self.field, step);
    }

    /// Se suelta la flecha.
    pub fn release(&mut self) {
        self.held = None;
    }

    /// Flecha que se mantiene: 1 la de subir, -1 la de bajar.
    pub fn held(&self) -> Option<i8> {
        self.held.map(|(step, _)| step)
    }

    /// Avanza el tiempo. `true` si ha cambiado la fecha.
    pub fn tick(&mut self, seconds: f32, values: &mut [u16; 5]) -> bool {
        let Some((step, left)) = &mut self.held else {
            return false;
        };
        *left -= seconds;
        if *left > 0.0 {
            return false;
        }
        *left = REPEAT_EVERY;
        *values = date_stepper_step(*values, self.field, *step);
        true
    }

    /// Una tecla: arriba y abajo cambian, izquierda y derecha cambian de campo
    /// y los números se escriben. `true` si la usó.
    pub fn key(&mut self, values: &mut [u16; 5], key: &str) -> bool {
        match key {
            "ArrowUp" => *values = date_stepper_step(*values, self.field, 1),
            "ArrowDown" => *values = date_stepper_step(*values, self.field, -1),
            "ArrowLeft" => self.select(self.field.saturating_sub(1)),
            "ArrowRight" => self.select(self.field + 1),
            _ => {
                let mut chars = key.chars();
                let (Some(c), None) = (chars.next(), chars.next()) else {
                    return false;
                };
                let Some(digit) = c.to_digit(10) else {
                    return false;
                };
                self.digit(values, digit as u16);
                return true;
            }
        }
        self.typed = None;
        true
    }

    fn digit(&mut self, values: &mut [u16; 5], digit: u16) {
        let (low, high) = limits(values, self.field);
        let first = self.typed.take();
        let value = first.map_or(digit, |first| first * 10 + digit);
        if value >= low {
            set(values, self.field, value.min(high));
        }
        // Con dos cifras, o si no cabe otra, se pasa al campo siguiente.
        if first.is_some() || digit * 10 > high {
            self.select(self.field + 1);
        } else {
            self.typed = Some(digit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_wrap_and_respect_the_month() {
        assert_eq!(date_stepper_step([31, 12, 26, 9, 30], 1, 1)[1], 1);
        assert_eq!(date_stepper_step([31, 1, 26, 9, 30], 1, 1)[0], 28);
        assert_eq!(date_stepper_step([28, 2, 28, 9, 30], 0, 1)[0], 29);
    }

    #[test]
    fn typing_two_digits_moves_to_the_next_field() {
        let mut values = [7, 12, 26, 9, 30];
        let mut editor = DateEditor::default();
        assert!(editor.key(&mut values, "2"));
        assert!(editor.key(&mut values, "5"));
        assert_eq!((values[0], editor.field), (25, 1));
        assert!(editor.key(&mut values, "7"));
        assert_eq!((values[1], editor.field), (7, 2));
    }

    #[test]
    fn holding_an_arrow_repeats_after_a_pause() {
        let mut values = [7, 12, 26, 9, 30];
        let mut editor = DateEditor::default();
        editor.press(&mut values, 1);
        assert!(!editor.tick(0.2, &mut values));
        assert!(editor.tick(0.3, &mut values));
        assert_eq!(values[0], 9);
    }
}

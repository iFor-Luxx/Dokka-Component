//! Cuentas con fechas y sus textos.

use dokka_calendar_panel::calendar_month;

/// Año, mes (1 a 12) y día.
pub type Date = (u16, u16, u16);

const SHORT: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

/// Nombres completos de los meses, para las ruedas.
pub fn month_names() -> Vec<String> {
    (1..=12)
        .map(|month| {
            let title = calendar_month((2000, month, 1), 0, true).title;
            title.trim_end_matches(" 2000").to_owned()
        })
        .collect()
}

/// Año y mes que quedan `by` meses más allá.
pub fn month_shift((year, month): (u16, u16), by: i32) -> (u16, u16) {
    let months = i32::from(year) * 12 + i32::from(month.max(1)) - 1 + by;
    (
        months.div_euclid(12) as u16,
        months.rem_euclid(12) as u16 + 1,
    )
}

fn days_in((year, month): (u16, u16)) -> u16 {
    calendar_month((year, month, 1), 0, true).days
}

/// La fecha `days` días después (o antes, si es negativo).
pub fn date_add((year, month, day): Date, days: i32) -> Date {
    let mut shown = (year, month);
    let mut day = i32::from(day) + days;
    while day < 1 {
        shown = month_shift(shown, -1);
        day += i32::from(days_in(shown));
    }
    while day > i32::from(days_in(shown)) {
        day -= i32::from(days_in(shown));
        shown = month_shift(shown, 1);
    }
    (shown.0, shown.1, day as u16)
}

/// Como `7 dic 2026`.
pub fn date_label((year, month, day): Date) -> String {
    let name = SHORT
        .get(usize::from(month.saturating_sub(1)))
        .unwrap_or(&"");
    format!("{day} {name} {year}")
}

/// Como `8:00 PM`, a partir de una hora de 0 a 23.
pub fn time_label(hour: u16, minute: u16) -> String {
    let half = if hour < 12 { "AM" } else { "PM" };
    let twelve = match hour % 12 {
        0 => 12,
        other => other,
    };
    format!("{twelve}:{minute:02} {half}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_days_crosses_months_and_years() {
        assert_eq!(date_add((2026, 12, 31), 1), (2027, 1, 1));
        assert_eq!(date_add((2028, 3, 1), -1), (2028, 2, 29));
        assert_eq!(date_add((2026, 12, 7), 7), (2026, 12, 14));
    }
}

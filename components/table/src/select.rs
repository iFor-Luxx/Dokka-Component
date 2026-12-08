//! Elegir, moverse con las flechas y ordenar.

use crate::TableRow;

fn ids(rows: &[TableRow], out: &mut Vec<usize>) {
    for row in rows {
        out.push(row.id);
        if row.open {
            ids(&row.children, out);
        }
    }
}

fn visible(rows: &[TableRow]) -> Vec<usize> {
    let mut out = Vec::new();
    ids(rows, &mut out);
    out
}

/// La fila que sigue (`forward`) o precede a `from`. En los extremos se queda.
pub fn table_step(rows: &[TableRow], from: Option<usize>, forward: bool) -> Option<usize> {
    let rows = visible(rows);
    let at = from.and_then(|id| rows.iter().position(|row| *row == id));
    let next = match at {
        Some(at) if forward => (at + 1).min(rows.len().saturating_sub(1)),
        Some(at) => at.saturating_sub(1),
        None => 0,
    };
    rows.get(next).copied()
}

/// Lo que queda elegido al pulsar `id`: solo ella; con `toggle` (Ctrl) se
/// añade o se quita, y con `range` (Shift) llega desde `anchor` hasta ella.
pub fn table_select(
    rows: &[TableRow],
    selected: &mut Vec<usize>,
    anchor: &mut Option<usize>,
    id: usize,
    toggle: bool,
    range: bool,
) {
    let shown = visible(rows);
    let place = |id| shown.iter().position(|row| *row == id);
    let ends = anchor.and_then(place).zip(place(id));
    if let Some((from, to)) = ends.filter(|_| range) {
        *selected = shown
            .get(from.min(to)..=from.max(to))
            .map_or_else(Vec::new, <[usize]>::to_vec);
        return;
    }
    if toggle {
        if let Some(at) = selected.iter().position(|row| *row == id) {
            selected.remove(at);
        } else {
            selected.push(id);
        }
    } else {
        *selected = vec![id];
    }
    *anchor = Some(id);
}

/// Ordena por la columna `column`; las hijas, dentro de su fila.
pub fn table_sort(rows: &mut [TableRow], column: usize, ascending: bool) {
    rows.sort_by_cached_key(|row| {
        let cell = row.cells.get(column);
        (
            cell.and_then(|cell| cell.order),
            cell.map(|cell| cell.text.to_lowercase()),
        )
    });
    if !ascending {
        rows.reverse();
    }
    for row in rows {
        table_sort(&mut row.children, column, ascending);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_takes_the_whole_stretch() {
        let rows: Vec<TableRow> = (0..5)
            .map(|id| TableRow {
                id,
                ..TableRow::default()
            })
            .collect();
        let (mut selected, mut anchor) = (Vec::new(), None);
        table_select(&rows, &mut selected, &mut anchor, 3, false, false);
        table_select(&rows, &mut selected, &mut anchor, 1, false, true);
        assert_eq!(selected, [1, 2, 3]);
        table_select(&rows, &mut selected, &mut anchor, 4, true, false);
        assert_eq!(selected, [1, 2, 3, 4]);
        assert_eq!(table_step(&rows, Some(4), true), Some(4));
    }
}

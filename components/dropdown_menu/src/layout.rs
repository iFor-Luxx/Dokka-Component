use dokka_scene::{Rect, Size};

use crate::{DropdownRow, DropdownStyle};

/// Medidas de cada estilo.
pub(crate) struct Metrics {
    pub width: f32,
    pub radius: f32,
    pub highlight_radius: f32,
    pub row: f32,
    pub separator: f32,
    /// Del borde del resaltado al contenido.
    pub inset: f32,
    pub text: f32,
    /// Lado del icono y ancho de su columna.
    pub icon: f32,
    pub icon_column: f32,
}

pub(crate) const PADDING: f32 = 6.0;

pub(crate) fn metrics(style: DropdownStyle) -> Metrics {
    match style {
        DropdownStyle::Actions => Metrics {
            width: 184.0,
            radius: 24.0,
            highlight_radius: 16.0,
            row: 40.0,
            separator: 9.0,
            inset: 14.0,
            text: 15.0,
            icon: 16.0,
            icon_column: 16.0,
        },
        DropdownStyle::Compact => Metrics {
            width: 200.0,
            radius: 20.0,
            highlight_radius: 14.0,
            row: 35.0,
            separator: 15.0,
            inset: 12.0,
            text: 14.0,
            icon: 18.0,
            icon_column: 20.0,
        },
    }
}

pub(crate) fn height(style: DropdownStyle, row: &DropdownRow) -> f32 {
    match row {
        DropdownRow::Item(_) => metrics(style).row,
        DropdownRow::Separator => metrics(style).separator,
    }
}

/// Tamaño del menú para estas filas.
pub fn dropdown_menu_size(style: DropdownStyle, rows: &[DropdownRow]) -> Size {
    let rows = rows.iter().map(|row| height(style, row)).sum::<f32>();
    Size {
        width: metrics(style).width,
        height: PADDING * 2.0 + rows,
    }
}

/// El botón se convierte en el menú, sin salirse de `screen`: centrado sobre él,
/// o en [`DropdownStyle::Compact`] alineado con su esquina superior derecha.
pub fn dropdown_menu_bounds(
    style: DropdownStyle,
    trigger: Rect,
    rows: &[DropdownRow],
    screen: Rect,
) -> Rect {
    let size = dropdown_menu_size(style, rows);
    let (x, y) = match style {
        DropdownStyle::Actions => (
            trigger.x + (trigger.width - size.width) / 2.0,
            trigger.y + (trigger.height - size.height) / 2.0,
        ),
        DropdownStyle::Compact => (trigger.x + trigger.width - size.width, trigger.y),
    };
    Rect {
        x: x.min(screen.x + screen.width - size.width).max(screen.x),
        y: y.min(screen.y + screen.height - size.height).max(screen.y),
        width: size.width,
        height: size.height,
    }
}

/// La acción bajo el cursor.
pub fn dropdown_menu_hit(
    style: DropdownStyle,
    rows: &[DropdownRow],
    bounds: Rect,
    x: f32,
    y: f32,
) -> Option<usize> {
    if x < bounds.x + PADDING || x > bounds.x + bounds.width - PADDING {
        return None;
    }
    let mut top = bounds.y + PADDING;
    for (index, row) in rows.iter().enumerate() {
        let next = top + height(style, row);
        if y >= top && y < next {
            return row.selectable().then_some(index);
        }
        top = next;
    }
    None
}

/// Con las flechas del teclado: la siguiente acción, dando la vuelta en los
/// extremos.
pub fn dropdown_menu_next(
    rows: &[DropdownRow],
    current: Option<usize>,
    down: bool,
) -> Option<usize> {
    let count = rows.len();
    if count == 0 {
        return None;
    }
    let step = if down { 1 } else { count - 1 };
    let mut index = current.unwrap_or(if down { count - 1 } else { 0 });
    for _ in 0..count {
        index = (index + step) % count;
        if rows.get(index).is_some_and(DropdownRow::selectable) {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<DropdownRow> {
        vec![
            DropdownRow::item("Renombrar"),
            DropdownRow::Separator,
            DropdownRow::item("Eliminar").destructive(),
        ]
    }

    #[test]
    fn arrows_skip_the_separators() {
        assert_eq!(dropdown_menu_next(&rows(), None, true), Some(0));
        assert_eq!(dropdown_menu_next(&rows(), Some(0), true), Some(2));
        assert_eq!(dropdown_menu_next(&rows(), Some(2), true), Some(0));
        assert_eq!(dropdown_menu_next(&rows(), None, false), Some(2));
    }

    #[test]
    fn it_sits_over_the_button_without_leaving_the_screen() {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: 600.0,
            height: 400.0,
        };
        let trigger = Rect {
            x: 240.0,
            y: 180.0,
            width: 120.0,
            height: 40.0,
        };
        let menu = dropdown_menu_bounds(DropdownStyle::Actions, trigger, &rows(), screen);
        assert_eq!(menu.x + menu.width / 2.0, 300.0);
        assert_eq!(menu.y + menu.height / 2.0, 200.0);
        let corner = Rect {
            x: 580.0,
            y: 390.0,
            ..trigger
        };
        let menu = dropdown_menu_bounds(DropdownStyle::Actions, corner, &rows(), screen);
        assert_eq!((menu.x + menu.width, menu.y + menu.height), (600.0, 400.0));
    }

    #[test]
    fn the_compact_menu_grows_from_the_top_right_corner_of_its_button() {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: 600.0,
            height: 400.0,
        };
        let trigger = Rect {
            x: 280.0,
            y: 100.0,
            width: 40.0,
            height: 40.0,
        };
        let menu = dropdown_menu_bounds(DropdownStyle::Compact, trigger, &rows(), screen);
        assert_eq!((menu.x + menu.width, menu.y), (320.0, 100.0));
    }
}

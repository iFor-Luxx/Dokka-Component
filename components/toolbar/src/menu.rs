//! Las filas del menú » con los botones que no caben.

use dokka_dropdown_menu::DropdownRow;

use crate::{ToolbarProps, toolbar_layout};

/// Los botones escondidos: por filas, con un separador entre grupos.
fn hidden(props: &ToolbarProps<'_>) -> Vec<Option<(usize, usize)>> {
    let layout = toolbar_layout(props);
    let mut rows = Vec::new();
    for (group, area) in layout.groups.iter().enumerate() {
        let Some(buttons) = props.groups.get(group).map(|g| &g.buttons) else {
            continue;
        };
        if area.is_some() {
            continue;
        }
        if !rows.is_empty() {
            rows.push(None);
        }
        rows.extend((0..buttons.len()).map(|index| Some((group, index))));
    }
    rows
}

/// El menú que abre ».
pub fn toolbar_overflow_rows(props: &ToolbarProps<'_>) -> Vec<DropdownRow> {
    hidden(props)
        .into_iter()
        .map(|row| {
            row.and_then(|(group, index)| props.groups.get(group)?.buttons.get(index))
                .map_or(DropdownRow::Separator, |button| {
                    DropdownRow::item(button.label.clone()).icon(button.icon)
                })
        })
        .collect()
}

/// El botón (grupo y puesto) que hay en la fila `row` de ese menú.
pub fn toolbar_overflow_item(props: &ToolbarProps<'_>, row: usize) -> Option<(usize, usize)> {
    hidden(props).get(row).copied().flatten()
}

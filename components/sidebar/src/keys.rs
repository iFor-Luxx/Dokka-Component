//! Las flechas arriba y abajo recorren las filas que se ven.

use crate::SidebarSection;

fn visible(sections: &[SidebarSection]) -> Vec<usize> {
    let mut out = Vec::new();
    for section in sections.iter().filter(|section| !section.closed) {
        for item in &section.items {
            out.push(item.id);
            if item.open {
                out.extend(item.children.iter().map(|child| child.id));
            }
        }
    }
    out
}

/// La fila que sigue (`forward`) o precede a `selected`. En los extremos se
/// queda donde está.
pub fn sidebar_step(
    sections: &[SidebarSection],
    selected: Option<usize>,
    forward: bool,
) -> Option<usize> {
    let rows = visible(sections);
    let at = selected.and_then(|id| rows.iter().position(|row| *row == id));
    let next = match at {
        Some(at) if forward => (at + 1).min(rows.len().saturating_sub(1)),
        Some(at) => at.saturating_sub(1),
        None => 0,
    };
    rows.get(next).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SidebarItem;

    #[test]
    fn it_skips_what_is_folded() {
        let row = |id| SidebarItem {
            id,
            ..SidebarItem::default()
        };
        let sections = [
            SidebarSection {
                items: vec![SidebarItem {
                    children: vec![row(2)],
                    ..row(1)
                }],
                ..SidebarSection::default()
            },
            SidebarSection {
                closed: true,
                items: vec![row(3)],
                ..SidebarSection::default()
            },
        ];
        assert_eq!(sidebar_step(&sections, Some(1), true), Some(1));
        assert_eq!(sidebar_step(&sections, None, true), Some(1));
    }
}

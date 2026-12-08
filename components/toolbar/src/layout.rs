//! Dónde va cada cosa y qué hay bajo el cursor.

use dokka_scene::Rect;
use dokka_search_field::search_clear_at;

use crate::{ToolbarButton, ToolbarHit, ToolbarProps, ToolbarSide};

/// Alto de la barra.
pub const TOOLBAR_HEIGHT: f32 = 56.0;
/// Alto de un grupo y ancho de un botón suelto: un círculo.
pub(crate) const ITEM: f32 = 36.0;
/// Ancho de un botón dentro de una cápsula, y lo que suma su flecha.
const BUTTON: f32 = 40.0;
const CHEVRON: f32 = 12.0;
const GAP: f32 = 10.0;
const PADDING: f32 = 12.0;
/// Ancho del buscador desplegado.
const SEARCH: f32 = 190.0;

/// Los sitios de la barra.
#[derive(Debug, Clone, Default)]
pub struct ToolbarLayout {
    /// El cristal de cada grupo; `None` si no cabe.
    pub groups: Vec<Option<Rect>>,
    /// El botón », si algo no cabe.
    pub overflow: Option<Rect>,
    /// La lupa o el buscador.
    pub search: Option<Rect>,
    /// Donde empieza el título.
    pub title_x: f32,
}

fn button_width(button: &ToolbarButton, alone: bool) -> f32 {
    let base = if alone { ITEM } else { BUTTON };
    base + if button.menu { CHEVRON } else { 0.0 }
}

fn group_width(buttons: &[ToolbarButton]) -> f32 {
    let alone = buttons.len() == 1;
    buttons.iter().map(|b| button_width(b, alone)).sum()
}

/// Reparte la barra: la navegación y el título a la izquierda; la lupa al
/// final y, antes, los grupos que quepan.
pub fn toolbar_layout(props: &ToolbarProps<'_>) -> ToolbarLayout {
    let bounds = props.bounds;
    let top = bounds.y + (bounds.height - ITEM) / 2.0;
    let rect = |x, width| Rect {
        x,
        y: top,
        width,
        height: ITEM,
    };
    let mut layout = ToolbarLayout {
        groups: vec![None; props.groups.len()],
        ..ToolbarLayout::default()
    };
    let mut left = bounds.x + PADDING;
    for (index, group) in props.groups.iter().enumerate() {
        if group.side == ToolbarSide::Leading {
            let width = group_width(&group.buttons);
            if let Some(slot) = layout.groups.get_mut(index) {
                *slot = Some(rect(left, width));
            }
            left += width + GAP;
        }
    }
    layout.title_x = left + 2.0;
    // Sin medir el texto: lo justo por letra.
    let title =
        (props.title.chars().count() as f32 * 8.0).max(props.subtitle.chars().count() as f32 * 6.0);
    let limit = layout.title_x + if title > 0.0 { title + GAP } else { 0.0 };

    let mut right = bounds.x + bounds.width - PADDING;
    if let Some(search) = props.search {
        let width = ITEM + (SEARCH - ITEM) * search.open.clamp(0.0, 1.0);
        right -= width;
        layout.search = Some(rect(right, width));
        right -= GAP;
    }
    let trailing: Vec<(usize, f32)> = props
        .groups
        .iter()
        .enumerate()
        .filter(|(_, group)| group.side == ToolbarSide::Trailing)
        .map(|(index, group)| (index, group_width(&group.buttons)))
        .collect();
    let needed: f32 = trailing.iter().map(|(_, width)| width + GAP).sum();
    let all_fit = right - needed + GAP >= limit;
    let room = if all_fit { limit } else { limit + ITEM + GAP };
    let mut hidden = false;
    for &(index, width) in trailing.iter().rev() {
        hidden |= right - width < room - GAP;
        if hidden {
            continue;
        }
        right -= width;
        if let Some(slot) = layout.groups.get_mut(index) {
            *slot = Some(rect(right, width));
        }
        right -= GAP;
    }
    if hidden {
        layout.overflow = Some(rect(right - ITEM, ITEM));
    }
    layout
}

/// El sitio de un botón dentro de su grupo.
pub fn toolbar_button(props: &ToolbarProps<'_>, group: usize, index: usize) -> Option<Rect> {
    let area = (*toolbar_layout(props).groups.get(group)?)?;
    let buttons = &props.groups.get(group)?.buttons;
    let alone = buttons.len() == 1;
    let before: f32 = buttons
        .iter()
        .take(index)
        .map(|b| button_width(b, alone))
        .sum();
    buttons.get(index).map(|button| Rect {
        x: area.x + before,
        width: button_width(button, alone),
        ..area
    })
}

/// Dónde cae `x` en un grupo, contado en botones: 0 es el centro del primero.
pub fn toolbar_position(props: &ToolbarProps<'_>, group: usize, x: f32) -> f32 {
    let count = props.groups.get(group).map_or(0, |g| g.buttons.len());
    let centers: Vec<f32> = (0..count)
        .filter_map(|index| toolbar_button(props, group, index))
        .map(|b| b.x + b.width / 2.0)
        .collect();
    for (index, pair) in centers.windows(2).enumerate() {
        if let [left, right] = *pair
            && x < right
        {
            return index as f32 + ((x - left) / (right - left)).max(0.0);
        }
    }
    centers.len().saturating_sub(1) as f32
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay en el punto. Los botones desactivados no cuentan.
pub fn toolbar_hit(props: &ToolbarProps<'_>, x: f32, y: f32) -> Option<ToolbarHit> {
    let layout = toolbar_layout(props);
    if let (Some(area), Some(search)) = (layout.search, props.search) {
        if search.open > 0.9 && search_clear_at(area, search.query, x, y) {
            return Some(ToolbarHit::Clear);
        }
        if inside(area, x, y) {
            return Some(ToolbarHit::Search);
        }
    }
    if layout.overflow.is_some_and(|area| inside(area, x, y)) {
        return Some(ToolbarHit::Overflow);
    }
    for (group, area) in layout.groups.iter().enumerate() {
        if !area.is_some_and(|area| inside(area, x, y)) {
            continue;
        }
        let buttons = &props.groups.get(group)?.buttons;
        return (0..buttons.len()).find_map(|index| {
            let on = toolbar_button(props, group, index).is_some_and(|area| inside(area, x, y));
            let usable = buttons.get(index).is_some_and(|b| !b.disabled);
            (on && usable).then_some(ToolbarHit::Button { group, index })
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use dokka_scene::{Color, Drawing};

    use super::*;
    use crate::ToolbarGroup;

    fn icon(_: Color) -> Drawing {
        Drawing { shapes: Vec::new() }
    }

    #[test]
    fn what_does_not_fit_goes_behind_the_overflow_button() {
        let group = |count| ToolbarGroup {
            side: ToolbarSide::Trailing,
            buttons: vec![ToolbarButton::new("a", icon); count],
        };
        let groups = [group(4), group(2)];
        let mut props = ToolbarProps {
            bounds: Rect {
                x: 0.0,
                y: 0.0,
                width: 600.0,
                height: TOOLBAR_HEIGHT,
            },
            title: "Notas",
            subtitle: "",
            groups: &groups,
            search: None,
            hovered: None,
            opened: None,
        };
        let wide = toolbar_layout(&props);
        assert!(wide.overflow.is_none() && wide.groups.iter().all(Option::is_some));
        props.bounds.width = 260.0;
        let narrow = toolbar_layout(&props);
        assert!(narrow.overflow.is_some());
        assert!(narrow.groups[0].is_none() && narrow.groups[1].is_some());
    }
}

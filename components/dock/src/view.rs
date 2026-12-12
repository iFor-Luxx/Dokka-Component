use crate::thumbnail::window_thumbnail;
use dokka_model::DockPosition;
use dokka_scene::{Panel, Rect, Scene};
use dokka_theme::{Theme, dock as measures};
use dokka_tooltip::{tooltip, tooltip_side};

use crate::dot::running_dot;
use crate::icon::dock_icon;
use crate::magnifier::Magnifier;
use crate::separator::dock_separator;
use crate::{DockLayout, DockProps};

/// Coloca el dock contra el borde de `screen` que digan sus propiedades.
pub fn dock_layout(screen: Rect, props: &DockProps<'_>) -> DockLayout {
    let scale = props.scale.max(0.1);
    let vertical = props.position != DockPosition::Bottom;
    let slot = measures::SLOT * scale;
    let gap = measures::GAP * scale;
    let padding = measures::PADDING * scale;
    let thickness = measures::HEIGHT * scale;
    let separator = props
        .separator_after
        .filter(|before| *before <= props.items.len());
    let separator_space = separator.map_or(0.0, |_| measures::DIVIDER_SPACE * scale);
    let count = props.items.len().max(1) as f32;
    let length = count * slot + (count - 1.0) * gap + padding * 2.0 + separator_space;

    // Todo se calcula a lo largo del dock y `pack` lo pasa a x/y.
    let (start, screen_cross, screen_thickness) = if vertical {
        (
            screen.y + (screen.height - length) / 2.0,
            screen.x,
            screen.width,
        )
    } else {
        (
            screen.x + (screen.width - length) / 2.0,
            screen.y,
            screen.height,
        )
    };
    let end = start + length;
    let pack = |along: f32, cross: f32, long: f32, thick: f32| {
        if vertical {
            Rect {
                x: cross,
                y: along,
                width: thick,
                height: long,
            }
        } else {
            Rect {
                x: along,
                y: cross,
                width: long,
                height: thick,
            }
        }
    };

    let magnification = props.magnification.clamp(0.0, 1.0);
    let magnifier = Magnifier {
        cursor: props
            .cursor
            .map_or(0.0, |(x, y)| if vertical { y } else { x }),
        range: measures::MAGNIFIED_NEIGHBOURS * (slot + gap),
        maximum_scale: 1.0 + (measures::MAXIMUM_SCALE - 1.0) * magnification,
        strength: if props.cursor.is_some() { 1.0 } else { 0.0 },
    };
    // El crecimiento se reparte por igual a ambos lados.
    let drift = (magnifier.shift_at(start) + magnifier.shift_at(end)) / 2.0;
    let moved = |rest: f32| rest + magnifier.shift_at(rest) - drift;

    let bar_cross = match props.position {
        DockPosition::Left => screen_cross + measures::DOCK_EDGE_MARGIN,
        DockPosition::Right => {
            screen_cross + screen_thickness - measures::DOCK_EDGE_MARGIN - thickness
        }
        DockPosition::Bottom => {
            screen_cross + screen_thickness - measures::DOCK_BOTTOM_MARGIN - thickness
        }
    };
    let step = slot + gap;
    let inset = (thickness - slot) / 2.0;
    let slots = props
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let after = match separator {
                Some(before) if index >= before => separator_space,
                _ => 0.0,
            };
            let rest = start + padding + index as f32 * step + after + slot / 2.0;
            let side = slot * magnifier.scale_at(rest);
            // El borde del lado de la pantalla conserva su aire; el interior crece.
            let cross = match props.position {
                DockPosition::Left => bar_cross + inset + item.lift,
                _ => bar_cross + thickness - inset - side - item.lift,
            };
            pack(moved(rest) - side / 2.0, cross, side, side)
        })
        .collect();

    DockLayout {
        bar: pack(
            moved(start),
            bar_cross,
            moved(end) - moved(start),
            thickness,
        ),
        slots,
        separator: separator.map(|before| {
            let rest = start + padding + before as f32 * step + (separator_space - gap) / 2.0;
            let line_inset = measures::DIVIDER_INSET * scale;
            pack(
                moved(rest),
                bar_cross + line_inset,
                measures::DIVIDER_WIDTH,
                thickness - line_inset * 2.0,
            )
        }),
    }
}

/// Número del icono bajo el punto.
pub fn dock_hit(layout: &DockLayout, x: f32, y: f32) -> Option<usize> {
    layout.slots.iter().position(|slot| {
        x >= slot.x && x < slot.x + slot.width && y >= slot.y && y < slot.y + slot.height
    })
}

/// La escena completa del dock.
pub fn dock(theme: &Theme, props: &DockProps<'_>, layout: &DockLayout) -> Scene {
    let scale = props.scale.max(0.1);
    let mut icons = Vec::with_capacity(layout.slots.len());
    let mut thumbnails = Vec::new();
    let mut dots = Vec::new();
    for (item, slot) in props.items.iter().zip(&layout.slots) {
        let bounds = match item.minimized {
            Some(window) => {
                let (thumbnail, badge) = window_thumbnail(window, *slot);
                thumbnails.push(thumbnail);
                badge
            }
            None => *slot,
        };
        icons.push(dock_icon(theme, bounds, item.image.clone(), scale));
        if item.running && item.minimized.is_none() {
            dots.push(running_dot(theme, layout.bar, *slot, props.position, scale));
        }
    }

    let labels = props
        .cursor
        .and_then(|(x, y)| dock_hit(layout, x, y))
        .and_then(|index| Some((props.items.get(index)?, layout.slots.get(index)?)))
        .filter(|(item, _)| !item.label.is_empty())
        .map(|(item, slot)| {
            let middle = slot.y + slot.height / 2.0;
            match props.position {
                DockPosition::Left => {
                    tooltip_side(theme, &item.label, middle, slot.x + slot.width, true)
                }
                DockPosition::Right => tooltip_side(theme, &item.label, middle, slot.x, false),
                DockPosition::Bottom => {
                    tooltip(theme, &item.label, slot.x + slot.width / 2.0, slot.y)
                }
            }
        })
        .into_iter()
        .collect();

    Scene {
        panel: Panel {
            bounds: layout.bar,
            corner_radius: measures::CORNER_RADIUS * scale,
            border_width: measures::BORDER_WIDTH,
            tint: theme.dock.background,
            border: theme.dock.border,
        },
        panel_shadow: None,
        panels: Vec::new(),
        glass: Vec::new(),
        flat_panels: Vec::new(),
        icons,
        dots,
        dividers: layout
            .separator
            .map(|bounds| dock_separator(theme, bounds))
            .into_iter()
            .collect(),
        cursors: Vec::new(),
        thumbnails,
        labels,
        texts: Vec::new(),
        highlight: None,
        overlay: None,
        submenu: None,
        lifted: Vec::new(),
        clipped: None,
        menu_drop: None,
        opacity: 1.0,
        scale: 1.0,
        blur: 0.0,
        header_veil: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DockItem;

    #[test]
    fn magnifies_the_icon_under_the_cursor() {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 200.0,
        };
        let items = vec![DockItem::default(); 5];
        let mut props = DockProps {
            items: &items,
            separator_after: Some(4),
            position: DockPosition::Bottom,
            scale: 1.0,
            magnification: 1.0,
            cursor: None,
        };
        let rest = dock_layout(screen, &props);
        let middle = rest.slots[2];
        props.cursor = Some((middle.x + middle.width / 2.0, middle.y + 10.0));
        let hovered = dock_layout(screen, &props);
        assert!(hovered.slots[2].width > rest.slots[2].width);
        assert!(hovered.bar.width > rest.bar.width);
    }
}

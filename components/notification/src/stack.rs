//! Las notificaciones de una app: apiladas o desplegadas en lista.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use crate::{Measure, NOTIFICATION_WIDTH};

/// Hueco entre las desplegadas.
pub const NOTIFICATION_STACK_GAP: f32 = 8.0;
/// Cuánto asoma cada una por debajo de la de delante, y cuánto se estrecha.
const PEEK: f32 = 8.0;
const NARROW: f32 = 10.0;
/// Cuántas se ven detrás de la primera.
const BEHIND: usize = 2;
const HEADER: f32 = 34.0;

/// Dónde va una del grupo. Se pintan de la última a la primera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotificationSlot {
    /// Desde el principio del grupo.
    pub y: f32,
    /// Cuánto se estrecha por cada lado.
    pub inset: f32,
    pub height: f32,
    /// Opacidad del icono y el texto: las de detrás no se leen.
    pub content: f32,
    pub opacity: f32,
}

/// Coloca un grupo con los altos `heights`; `open` va de apilado (0) a lista (1).
pub fn notification_stack(heights: &[f32], open: f32) -> Vec<NotificationSlot> {
    let open = open.clamp(0.0, 1.0);
    let first = heights.first().copied().unwrap_or(0.0);
    let mix = |from: f32, to: f32| from + (to - from) * open;
    let mut listed = 0.0;
    heights
        .iter()
        .enumerate()
        .map(|(index, &height)| {
            let depth = index.min(BEHIND) as f32;
            let slot = NotificationSlot {
                y: mix(PEEK * depth, listed),
                inset: mix(NARROW * depth, 0.0),
                height: mix(first, height),
                content: if index == 0 { 1.0 } else { open },
                opacity: if index > BEHIND { open } else { 1.0 },
            };
            listed += height + NOTIFICATION_STACK_GAP;
            slot
        })
        .collect()
}

/// El nombre de la app y "Mostrar menos", encima del grupo desplegado.
#[derive(Debug, Clone)]
pub struct NotificationHeader {
    pub name: Text,
    pub less: Panel,
    pub label: Text,
    /// Lo que baja el grupo para dejarle sitio.
    pub height: f32,
    pub opacity: f32,
}

pub fn notification_header(
    theme: &Theme,
    name: &str,
    x: f32,
    y: f32,
    open: f32,
    measure: &Measure,
) -> NotificationHeader {
    let open = open.clamp(0.0, 1.0);
    let label = "Mostrar menos";
    let width = measure(label, 12.0, false) + 24.0;
    let less = Rect {
        x: x + NOTIFICATION_WIDTH - width,
        y,
        width,
        height: 24.0,
    };
    let text = |x: f32, content: &str, size: f32, is_bold: bool, color: Color, align| Text {
        x,
        center_y: y + 12.0,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align,
    };
    let ink = theme.menu.text;
    NotificationHeader {
        name: text(x + 6.0, name, 15.0, true, ink, TextAlign::Left),
        less: Panel {
            bounds: less,
            corner_radius: 12.0,
            border_width: 1.0,
            tint: theme.menu.background,
            border: theme.menu.border,
        },
        label: text(
            less.x + width / 2.0,
            label,
            12.0,
            false,
            ink,
            TextAlign::Center,
        ),
        height: HEADER * open,
        opacity: open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stack_opens_into_a_list() {
        let heights = [62.0, 79.0, 62.0, 62.0];
        let closed = notification_stack(&heights, 0.0);
        assert_eq!((closed[1].y, closed[1].height), (8.0, 62.0));
        assert_eq!(closed[3].opacity, 0.0);
        let open = notification_stack(&heights, 1.0);
        assert_eq!((open[2].y, open[2].inset), (62.0 + 79.0 + 16.0, 0.0));
    }
}

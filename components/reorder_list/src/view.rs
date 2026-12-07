use std::sync::Arc;

use dokka_scene::{Divider, Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_switch::{SwitchProps, switch_panels, switch_touch};
use dokka_theme::{Theme, settings as measures};

/// Una fila.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReorderRow<'a> {
    /// Nombre.
    pub label: &'a str,
    /// Su interruptor está encendido.
    pub on: bool,
}

/// Fila que se está arrastrando.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReorderDrag {
    /// Su número en `rows`.
    pub index: usize,
    /// Altura del cursor.
    pub pointer_y: f32,
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReorderHit {
    /// La fila, para empezar a arrastrarla.
    Row(usize),
    /// El interruptor de una fila.
    Switch(usize),
}

/// Piezas que hay que pintar.
#[derive(Debug, Clone)]
pub struct ReorderParts {
    /// Tarjeta, resaltado e interruptores.
    pub panels: Vec<Panel>,
    /// Líneas entre filas.
    pub dividers: Vec<Divider>,
    /// Tiradores.
    pub icons: Vec<Icon>,
    /// Nombres.
    pub texts: Vec<Text>,
}

/// Alto de una lista de `rows` filas.
pub fn reorder_list_height(rows: usize) -> f32 {
    measures::CONTENT_ROW_HEIGHT * rows as f32
}

/// Puesto donde caería la fila arrastrada con el cursor en `pointer_y`.
pub fn reorder_list_target(y: f32, rows: usize, pointer_y: f32) -> usize {
    (((pointer_y - y) / measures::CONTENT_ROW_HEIGHT).max(0.0) as usize).min(rows.saturating_sub(1))
}

fn row_bounds(x: f32, top: f32, width: f32) -> Rect {
    Rect {
        x,
        y: top,
        width,
        height: measures::CONTENT_ROW_HEIGHT,
    }
}

/// Qué hay bajo el punto, para una lista con su esquina en (`x`, `y`).
pub fn reorder_list_hit(
    x: f32,
    y: f32,
    width: f32,
    rows: usize,
    px: f32,
    py: f32,
) -> Option<ReorderHit> {
    if px < x || px >= x + width || py < y || py >= y + reorder_list_height(rows) {
        return None;
    }
    let index = reorder_list_target(y, rows, py);
    let top = y + index as f32 * measures::CONTENT_ROW_HEIGHT;
    let area = switch_touch(row_bounds(x, top, width));
    Some(if px >= area.x && px < area.x + area.width {
        ReorderHit::Switch(index)
    } else {
        ReorderHit::Row(index)
    })
}

/// La lista con su esquina en (`x`, `y`).
pub fn reorder_list(
    theme: &Theme,
    x: f32,
    y: f32,
    width: f32,
    rows: &[ReorderRow<'_>],
    drag: Option<ReorderDrag>,
) -> ReorderParts {
    let row_height = measures::CONTENT_ROW_HEIGHT;
    let group = SettingsGroupProps {
        top: y,
        rows: vec![String::new(); rows.len()],
        heights: vec![row_height; rows.len()],
        width,
    };
    let shift = x - measures::CONTENT_LEFT;
    let mut card = group_panel(theme, &group);
    card.bounds.x += shift;
    let mut dividers = group_dividers(theme, &group);
    for divider in &mut dividers {
        divider.bounds.x += shift;
    }
    // Orden en pantalla: la arrastrada ocupa ya el puesto donde caería.
    let mut order: Vec<usize> = (0..rows.len()).collect();
    let drag = drag.filter(|drag| drag.index < rows.len());
    let floating = drag.map(|drag| {
        order.remove(drag.index);
        order.insert(
            reorder_list_target(y, rows.len(), drag.pointer_y),
            drag.index,
        );
        let last = y + reorder_list_height(rows.len()) - row_height;
        (drag.pointer_y - row_height / 2.0).clamp(y, last)
    });
    let mut panels = vec![card];
    if let Some(top) = floating {
        panels.push(Panel {
            bounds: row_bounds(x, top, width),
            corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
            border_width: 0.0,
            tint: theme.settings.hover,
            border: theme.settings.hover,
        });
    }
    let grip = Arc::new(dokka_icons::settings_grip_icon(theme.settings.card_text));
    let mut icons = Vec::new();
    let mut texts = Vec::new();
    for (position, index) in order.into_iter().enumerate() {
        let Some(row) = rows.get(index) else {
            continue;
        };
        let resting = y + position as f32 * row_height;
        let top = match (drag, floating) {
            (Some(drag), Some(top)) if drag.index == index => top,
            _ => resting,
        };
        let side = measures::REORDER_GRIP_SIDE;
        icons.push(Icon {
            x: x + measures::CONTENT_PADDING,
            y: top + (row_height - side) / 2.0,
            side,
            image: Some(IconImage::Drawing(Arc::clone(&grip))),
            placeholder: theme.settings.card_text,
            placeholder_radius: 0.0,
        });
        texts.push(Text {
            x: x + measures::CONTENT_PADDING + side + measures::REORDER_GRIP_GAP,
            center_y: top + row_height / 2.0,
            content: row.label.to_owned(),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: theme.settings.row_text,
            align: TextAlign::Left,
        });
        panels.extend(switch_panels(
            theme,
            switch_touch(row_bounds(x, top, width)),
            &SwitchProps { on: row.on },
        ));
    }
    ReorderParts {
        panels,
        dividers,
        icons,
        texts,
    }
}

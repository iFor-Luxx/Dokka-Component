use std::sync::Arc;

use dokka_scene::{
    Color, DRAWING_SIDE, Divider, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign,
};
use dokka_settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_theme::{Theme, settings as measures};

/// Una fila.
#[derive(Debug, Clone)]
pub struct NavigationRow<'a> {
    /// Nombre.
    pub label: &'a str,
    /// Color del cuadro del icono.
    pub color: Color,
    /// Dibujo blanco del icono.
    pub glyph: Arc<Drawing>,
}

/// Piezas que hay que pintar.
#[derive(Debug, Clone)]
pub struct NavigationParts {
    /// Tarjeta y resaltado de la fila señalada.
    pub panels: Vec<Panel>,
    /// Líneas entre filas.
    pub dividers: Vec<Divider>,
    /// Cuadro, dibujo y flecha de cada fila.
    pub icons: Vec<Icon>,
    /// Nombres.
    pub texts: Vec<Text>,
}

/// Alto de una lista de `rows` filas.
pub fn navigation_list_height(rows: usize) -> f32 {
    measures::CONTENT_ROW_HEIGHT * rows as f32
}

/// Fila bajo el punto, para una lista con su esquina en (`x`, `y`).
pub fn navigation_list_hit(
    x: f32,
    y: f32,
    width: f32,
    rows: usize,
    px: f32,
    py: f32,
) -> Option<usize> {
    let inside = px >= x && px < x + width && py >= y && py < y + navigation_list_height(rows);
    inside.then(|| ((py - y) / measures::CONTENT_ROW_HEIGHT) as usize)
}

fn square(color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::RoundedRect {
            x: 0.0,
            y: 0.0,
            width: DRAWING_SIDE,
            height: DRAWING_SIDE,
            radius: measures::BADGE_CANVAS_RADIUS,
            color,
        }],
    }
}

fn icon(x: f32, y: f32, side: f32, drawing: Arc<Drawing>, placeholder: Color) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(drawing)),
        placeholder,
        placeholder_radius: 0.0,
    }
}

/// La lista con su esquina en (`x`, `y`).
pub fn navigation_list(
    theme: &Theme,
    x: f32,
    y: f32,
    width: f32,
    rows: &[NavigationRow<'_>],
    hovered: Option<usize>,
) -> NavigationParts {
    let row_height = measures::CONTENT_ROW_HEIGHT;
    let group = SettingsGroupProps {
        top: y,
        rows: vec![String::new(); rows.len()],
        heights: vec![row_height; rows.len()],
        width,
    };
    // `settings_group` coloca la tarjeta en la columna de contenido: se mueve a `x`.
    let shift = x - measures::CONTENT_LEFT;
    let mut card = group_panel(theme, &group);
    card.bounds.x += shift;
    let mut dividers = group_dividers(theme, &group);
    for divider in &mut dividers {
        divider.bounds.x += shift;
    }
    let mut panels = vec![card];
    if let Some(row) = hovered.filter(|row| *row < rows.len()) {
        panels.push(Panel {
            bounds: Rect {
                x,
                y: y + row as f32 * row_height,
                width,
                height: row_height,
            },
            corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
            border_width: 0.0,
            tint: theme.settings.hover,
            border: theme.settings.hover,
        });
    }
    let chevron = Arc::new(dokka_icons::submenu_chevron_icon(theme.settings.card_text));
    let mut icons = Vec::new();
    let mut texts = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let middle = y + index as f32 * row_height + row_height / 2.0;
        let left = x + measures::CONTENT_PADDING;
        let side = measures::BADGE_SIDE;
        let inset = (side - measures::ROW_ICON_SIDE) / 2.0;
        let top = middle - side / 2.0;
        icons.push(icon(
            left,
            top,
            side,
            Arc::new(square(row.color)),
            row.color,
        ));
        icons.push(icon(
            left + inset,
            top + inset,
            measures::ROW_ICON_SIDE,
            Arc::clone(&row.glyph),
            row.color,
        ));
        let arrow = measures::GENERAL_CHEVRON_SIDE;
        icons.push(icon(
            x + width - measures::CONTENT_PADDING - arrow,
            middle - arrow / 2.0,
            arrow,
            Arc::clone(&chevron),
            theme.settings.card_text,
        ));
        texts.push(Text {
            x: left + side + measures::BADGE_TEXT_GAP,
            center_y: middle,
            content: row.label.to_owned(),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: theme.settings.row_text,
            align: TextAlign::Left,
        });
    }
    NavigationParts {
        panels,
        dividers,
        icons,
        texts,
    }
}

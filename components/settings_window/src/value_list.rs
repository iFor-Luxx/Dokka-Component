//! Tarjeta de filas con un nombre a la izquierda y su valor a la derecha, con
//! un cuadro de color opcional.

use std::sync::Arc;

use dokka_scene::{
    Color, DRAWING_SIDE, Divider, Drawing, Icon, IconImage, Panel, Shape, Text, TextAlign,
};
use dokka_settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_theme::{Theme, settings as measures};

/// Una fila.
#[derive(Debug, Clone, Default)]
pub(crate) struct ValueRow<'a> {
    /// Nombre.
    pub(crate) label: &'a str,
    /// Valor a la derecha.
    pub(crate) value: &'a str,
    /// Cuadro de color con su dibujo blanco, si la fila lo lleva.
    pub(crate) badge: Option<(Color, Arc<Drawing>)>,
}

/// Piezas que hay que pintar.
#[derive(Debug, Clone)]
pub(crate) struct ValueParts {
    /// La tarjeta.
    pub(crate) panel: Panel,
    /// Líneas entre filas.
    pub(crate) dividers: Vec<Divider>,
    /// Cuadros y dibujos.
    pub(crate) icons: Vec<Icon>,
    /// Nombres y valores.
    pub(crate) texts: Vec<Text>,
}

/// Alto de una lista de `rows` filas.
pub(crate) fn value_list_height(rows: usize) -> f32 {
    measures::CONTENT_ROW_HEIGHT * rows as f32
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

/// La lista con su esquina en (`x`, `y`).
pub(crate) fn value_list(
    theme: &Theme,
    x: f32,
    y: f32,
    width: f32,
    rows: &[ValueRow<'_>],
) -> ValueParts {
    let row_height = measures::CONTENT_ROW_HEIGHT;
    let group = SettingsGroupProps {
        top: y,
        rows: vec![String::new(); rows.len()],
        heights: vec![row_height; rows.len()],
        width,
    };
    let shift = x - measures::CONTENT_LEFT;
    let mut panel = group_panel(theme, &group);
    panel.bounds.x += shift;
    let mut dividers = group_dividers(theme, &group);
    for divider in &mut dividers {
        divider.bounds.x += shift;
    }
    let mut icons = Vec::new();
    let mut texts = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let middle = y + index as f32 * row_height + row_height / 2.0;
        let mut left = x + measures::CONTENT_PADDING;
        if let Some((color, glyph)) = &row.badge {
            let side = measures::BADGE_SIDE;
            let inset = (side - measures::ROW_ICON_SIDE) / 2.0;
            for (at, size, drawing) in [
                (0.0, side, Arc::new(square(*color))),
                (inset, measures::ROW_ICON_SIDE, Arc::clone(glyph)),
            ] {
                icons.push(Icon {
                    x: left + at,
                    y: middle - side / 2.0 + at,
                    side: size,
                    image: Some(IconImage::Drawing(drawing)),
                    placeholder: *color,
                    placeholder_radius: 0.0,
                });
            }
            left += side + measures::BADGE_TEXT_GAP;
        }
        for (at, content, color, align) in [
            (left, row.label, theme.settings.row_text, TextAlign::Left),
            (
                x + width - measures::CONTENT_PADDING,
                row.value,
                theme.settings.card_text,
                TextAlign::Right,
            ),
        ] {
            texts.push(Text {
                x: at,
                center_y: middle,
                content: content.to_owned(),
                size: measures::CONTENT_LABEL_SIZE,
                is_bold: false,
                color,
                align,
            });
        }
    }
    ValueParts {
        panel,
        dividers,
        icons,
        texts,
    }
}

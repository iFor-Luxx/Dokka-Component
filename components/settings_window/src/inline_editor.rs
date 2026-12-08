//! Casilla editable en una tarjeta: el texto con su cursor y, debajo,
//! "Aplicar" y "Cancelar".

use dokka_scene::{Divider, Panel, Text, TextAlign};
use dokka_settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_theme::{Theme, settings as measures};

/// Piezas que hay que pintar.
#[derive(Debug, Clone)]
pub(crate) struct EditorParts {
    /// La tarjeta.
    pub(crate) panel: Panel,
    /// Línea entre las dos filas.
    pub(crate) dividers: Vec<Divider>,
    /// Textos.
    pub(crate) texts: [Text; 3],
}

/// Alto de la casilla.
pub(crate) fn inline_editor_height() -> f32 {
    measures::CONTENT_ROW_HEIGHT * 2.0
}

/// La casilla con su esquina en (`x`, `y`) y el texto `draft`.
pub(crate) fn inline_editor(theme: &Theme, x: f32, y: f32, width: f32, draft: &str) -> EditorParts {
    let row_height = measures::CONTENT_ROW_HEIGHT;
    let group = SettingsGroupProps {
        top: y,
        rows: vec![String::new(); 2],
        heights: vec![row_height; 2],
        width,
    };
    let shift = x - measures::CONTENT_LEFT;
    let mut panel = group_panel(theme, &group);
    panel.bounds.x += shift;
    let mut dividers = group_dividers(theme, &group);
    for divider in &mut dividers {
        divider.bounds.x += shift;
    }
    let line = |at, row: f32, content: String, align| Text {
        x: at,
        center_y: y + row * row_height + row_height / 2.0,
        content,
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: false,
        color: theme.settings.row_text,
        align,
    };
    let left = x + measures::CONTENT_PADDING;
    let right = x + width - measures::CONTENT_PADDING;
    EditorParts {
        panel,
        dividers,
        texts: [
            line(left, 0.0, format!("{draft}▏"), TextAlign::Left),
            line(left, 1.0, "Aplicar".to_owned(), TextAlign::Left),
            line(right, 1.0, "Cancelar".to_owned(), TextAlign::Right),
        ],
    }
}

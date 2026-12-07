use dokka_scene::{Divider, Panel, Text, TextAlign};
use dokka_settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_theme::{Theme, settings as measures};

/// Lo que necesita la casilla.
#[derive(Debug, Clone, Copy, Default)]
pub struct DropdownProps<'a> {
    /// Nombre a la izquierda.
    pub label: &'a str,
    /// Todas las opciones.
    pub options: &'a [&'a str],
    /// Opción elegida.
    pub selected: usize,
    /// La lista está desplegada.
    pub open: bool,
    /// Primera opción visible, para desplazar listas largas.
    pub first: usize,
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropdownHit {
    /// La fila de arriba: abre o cierra.
    Toggle,
    /// Una opción, por su número en `options`.
    Option(usize),
}

/// Piezas que hay que pintar.
#[derive(Debug, Clone)]
pub struct DropdownParts {
    /// La tarjeta.
    pub panel: Panel,
    /// Líneas entre filas.
    pub dividers: Vec<Divider>,
    /// Textos.
    pub texts: Vec<Text>,
}

/// Cuántas opciones se ven a la vez.
pub fn dropdown_list_visible() -> usize {
    6
}

fn rows(props: &DropdownProps<'_>) -> usize {
    if props.open {
        1 + props.options.len().min(dropdown_list_visible())
    } else {
        1
    }
}

/// Alto actual de la casilla.
pub fn dropdown_list_height(props: &DropdownProps<'_>) -> f32 {
    measures::CONTENT_ROW_HEIGHT * rows(props) as f32
}

/// Qué hay bajo el punto, para una casilla con su esquina en (`x`, `y`).
pub fn dropdown_list_hit(
    x: f32,
    y: f32,
    width: f32,
    props: &DropdownProps<'_>,
    px: f32,
    py: f32,
) -> Option<DropdownHit> {
    if px < x || px >= x + width || py < y || py >= y + dropdown_list_height(props) {
        return None;
    }
    let row = ((py - y) / measures::CONTENT_ROW_HEIGHT) as usize;
    match row.checked_sub(1) {
        None => Some(DropdownHit::Toggle),
        Some(slot) => {
            let index = props.first.saturating_add(slot);
            (index < props.options.len()).then_some(DropdownHit::Option(index))
        }
    }
}

/// La casilla con su esquina en (`x`, `y`).
pub fn dropdown_list(
    theme: &Theme,
    x: f32,
    y: f32,
    width: f32,
    props: &DropdownProps<'_>,
) -> DropdownParts {
    let row_height = measures::CONTENT_ROW_HEIGHT;
    let count = rows(props);
    let group = SettingsGroupProps {
        top: y,
        rows: vec![String::new(); count],
        heights: vec![row_height; count],
        width,
    };
    let shift = x - measures::CONTENT_LEFT;
    let mut panel = group_panel(theme, &group);
    panel.bounds.x += shift;
    let mut dividers = group_dividers(theme, &group);
    for divider in &mut dividers {
        divider.bounds.x += shift;
    }
    let line = |at, row: usize, content: String, color, align| Text {
        x: at,
        center_y: y + row as f32 * row_height + row_height / 2.0,
        content,
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: false,
        color,
        align,
    };
    let left = x + measures::CONTENT_PADDING;
    let current = props.options.get(props.selected).copied().unwrap_or("—");
    let arrow = if props.open { " ▴" } else { " ▾" };
    let mut texts = vec![
        line(
            left,
            0,
            props.label.to_owned(),
            theme.settings.row_text,
            TextAlign::Left,
        ),
        line(
            x + width - measures::CONTENT_PADDING,
            0,
            format!("{current}{arrow}"),
            theme.settings.card_text,
            TextAlign::Right,
        ),
    ];
    if props.open {
        let shown = props
            .options
            .iter()
            .enumerate()
            .skip(props.first)
            .take(dropdown_list_visible());
        for (slot, (index, option)) in shown.enumerate() {
            let content = if index == props.selected {
                format!("✓ {option}")
            } else {
                (*option).to_owned()
            };
            texts.push(line(
                left,
                slot + 1,
                content,
                theme.settings.row_text,
                TextAlign::Left,
            ));
        }
    }
    DropdownParts {
        panel,
        dividers,
        texts,
    }
}

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::Theme;

use crate::TextEdit;

const PADDING: f32 = 12.0;
const RADIUS: f32 = 10.0;
const TEXT_SIZE: f32 = 14.0;
const CARET_WIDTH: f32 = 1.5;
const CARET_HEIGHT: f32 = 18.0;
const CLEAR_SIDE: f32 = 16.0;
/// Hueco entre el texto y el botón de borrar.
const CLEAR_GAP: f32 = 8.0;
const RING_WIDTH: f32 = 3.5;
const ACCENT: Color = Color::rgba(0, 122, 255, 255);

fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

/// Cómo está el campo.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextFieldProps<'a> {
    /// Texto de ayuda cuando está vacío.
    pub placeholder: &'a str,
    /// Tiene el foco.
    pub focused: bool,
    /// Fase del parpadeo del cursor.
    pub caret_visible: bool,
}

/// Piezas que hay que pintar, en este orden. El texto, la selección y el cursor
/// se recortan a `clip`.
#[derive(Debug, Clone)]
pub struct TextFieldParts {
    /// Anillo de foco, alrededor del campo.
    pub ring: Option<Panel>,
    /// El campo.
    pub panel: Panel,
    /// Zona del texto.
    pub clip: Rect,
    /// Fondo de lo seleccionado.
    pub selection: Option<Panel>,
    /// Lo escrito o el texto de ayuda.
    pub text: Text,
    /// Cursor.
    pub caret: Option<Panel>,
    /// Botón de borrar, si hay algo escrito.
    pub clear: Option<Icon>,
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFieldHit {
    /// El texto.
    Text,
    /// El botón de borrar.
    Clear,
}

/// Zona del texto: deja sitio al botón de borrar cuando está.
fn content(bounds: Rect, edit: &TextEdit) -> Rect {
    let clear = if edit.text().is_empty() {
        0.0
    } else {
        CLEAR_SIDE + CLEAR_GAP
    };
    Rect {
        x: bounds.x + PADDING,
        y: bounds.y,
        width: (bounds.width - PADDING * 2.0 - clear).max(0.0),
        height: bounds.height,
    }
}

fn width_to(edit: &TextEdit, index: usize, measure: &dyn Fn(&str) -> f32) -> f32 {
    let head: String = edit.text().chars().take(index).collect();
    measure(&head)
}

/// Cuánto se corre el texto hacia la izquierda para que el cursor se vea.
fn scroll(area: Rect, edit: &TextEdit, measure: &dyn Fn(&str) -> f32) -> f32 {
    (width_to(edit, edit.caret(), measure) + CARET_WIDTH - area.width).max(0.0)
}

fn clear_bounds(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + bounds.width - PADDING - CLEAR_SIDE,
        y: bounds.y + (bounds.height - CLEAR_SIDE) / 2.0,
        width: CLEAR_SIDE,
        height: CLEAR_SIDE,
    }
}

/// Un círculo con un aspa.
fn clear_drawing(circle: Color, cross: Color) -> Drawing {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 10.0,
        color: cross,
    };
    Drawing {
        shapes: vec![
            Shape::Circle {
                x: 50.0,
                y: 50.0,
                radius: 50.0,
                color: circle,
            },
            line((33.0, 33.0), (67.0, 67.0)),
            line((67.0, 33.0), (33.0, 67.0)),
        ],
    }
}

/// El campo en `bounds`. `measure` da el ancho de un texto a 14 puntos, que solo
/// tu pintor conoce.
pub fn text_field(
    theme: &Theme,
    bounds: Rect,
    edit: &TextEdit,
    props: &TextFieldProps,
    measure: &dyn Fn(&str) -> f32,
) -> TextFieldParts {
    let clear_color = Color::rgba(0, 0, 0, 0);
    let flat = |bounds, radius, tint| Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: clear_color,
    };
    let area = content(bounds, edit);
    let start = area.x - scroll(area, edit, measure);
    let middle = bounds.y + bounds.height / 2.0;
    let line = |x, width| Rect {
        x,
        y: middle - CARET_HEIGHT / 2.0,
        width,
        height: CARET_HEIGHT,
    };

    let ring = props.focused.then(|| Panel {
        bounds: Rect {
            x: bounds.x - RING_WIDTH,
            y: bounds.y - RING_WIDTH,
            width: bounds.width + RING_WIDTH * 2.0,
            height: bounds.height + RING_WIDTH * 2.0,
        },
        corner_radius: RADIUS + RING_WIDTH,
        border_width: RING_WIDTH,
        tint: clear_color,
        border: faded(ACCENT, 130),
    });
    let selection = edit
        .selection()
        .filter(|_| props.focused)
        .map(|(from, to)| {
            let left = width_to(edit, from, measure);
            let right = width_to(edit, to, measure);
            flat(line(start + left, right - left), 3.0, faded(ACCENT, 90))
        });
    let caret = (props.focused && props.caret_visible && edit.selection().is_none()).then(|| {
        let x = start + width_to(edit, edit.caret(), measure);
        flat(line(x, CARET_WIDTH), 0.0, ACCENT)
    });
    let empty = edit.text().is_empty();
    let text = Text {
        x: start,
        center_y: middle,
        content: if empty {
            props.placeholder.to_owned()
        } else {
            edit.text().to_owned()
        },
        size: TEXT_SIZE,
        is_bold: false,
        color: if empty {
            faded(theme.settings.row_text, 110)
        } else {
            theme.settings.row_text
        },
        align: TextAlign::Left,
    };
    let clear = (!empty).then(|| {
        let at = clear_bounds(bounds);
        // El aspa, del color contrario al círculo.
        let light = theme.settings.row_text.red > 128;
        let cross = if light {
            Color::rgba(40, 40, 44, 255)
        } else {
            Color::rgba(255, 255, 255, 255)
        };
        let drawing = clear_drawing(faded(theme.settings.row_text, 120), cross);
        Icon {
            x: at.x,
            y: at.y,
            side: at.width,
            image: Some(IconImage::Drawing(Arc::new(drawing))),
            placeholder: clear_color,
            placeholder_radius: 0.0,
        }
    });

    TextFieldParts {
        ring,
        panel: Panel {
            bounds,
            corner_radius: RADIUS,
            border_width: 1.0,
            tint: theme.settings.card,
            border: theme.settings.card_border,
        },
        clip: area,
        selection,
        text,
        caret,
        clear,
    }
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay bajo el punto.
pub fn text_field_hit(bounds: Rect, edit: &TextEdit, x: f32, y: f32) -> Option<TextFieldHit> {
    if !inside(bounds, x, y) {
        return None;
    }
    let area = content(bounds, edit);
    Some(if !edit.text().is_empty() && x >= area.x + area.width {
        TextFieldHit::Clear
    } else {
        TextFieldHit::Text
    })
}

/// Entre qué letras cae la abscisa `x`, para poner ahí el cursor.
pub fn text_field_index(
    bounds: Rect,
    edit: &TextEdit,
    x: f32,
    measure: &dyn Fn(&str) -> f32,
) -> usize {
    let area = content(bounds, edit);
    let at = x - area.x + scroll(area, edit, measure);
    let mut before = 0.0;
    for index in 1..=edit.text().chars().count() {
        let width = width_to(edit, index, measure);
        if at < (before + width) / 2.0 {
            return index - 1;
        }
        before = width;
    }
    edit.text().chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 200.0,
        height: 36.0,
    };

    fn ten_per_letter(text: &str) -> f32 {
        text.chars().count() as f32 * 10.0
    }

    #[test]
    fn a_click_lands_between_the_nearest_letters() {
        let edit = TextEdit::new("hola");
        let index = |x| text_field_index(BOUNDS, &edit, x, &ten_per_letter);
        assert_eq!(index(0.0), 0);
        assert_eq!(index(PADDING + 14.0), 1);
        assert_eq!(index(PADDING + 16.0), 2);
        assert_eq!(index(190.0), 4);
    }

    #[test]
    fn the_clear_button_only_exists_with_text() {
        let x = BOUNDS.width - PADDING - 4.0;
        let hit = |edit: &TextEdit| text_field_hit(BOUNDS, edit, x, 18.0);
        assert_eq!(hit(&TextEdit::new("a")), Some(TextFieldHit::Clear));
        assert_eq!(hit(&TextEdit::default()), Some(TextFieldHit::Text));
    }
}

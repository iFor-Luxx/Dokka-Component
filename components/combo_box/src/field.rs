//! La casilla con su botón cuadrado, en las proporciones de la imagen de la
//! guía de Apple ("Combo boxes").

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape};
use dokka_text_field::{TextEdit, TextFieldParts, TextFieldProps, text_field};
use dokka_theme::Theme;

pub const COMBO_HEIGHT: f32 = 28.0;
const RADIUS: f32 = 8.0;
const BUTTON: f32 = 23.0;
const INSET: f32 = 2.5;
const RING: f32 = 3.5;
/// El hueco que el campo de texto guarda para su botón de borrar, que aquí no
/// se usa.
const CLEAR_ROOM: f32 = 24.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct ComboProps<'a> {
    /// Texto de ayuda cuando está vacía.
    pub placeholder: &'a str,
    /// Se está escribiendo en ella.
    pub focused: bool,
    /// Fase del parpadeo del cursor.
    pub caret_visible: bool,
    /// La lista está abierta.
    pub open: bool,
}

/// Pinta `field` (como un campo de texto, sin su botón de borrar), luego el
/// botón y su flecha.
#[derive(Debug, Clone)]
pub struct ComboParts {
    pub field: TextFieldParts,
    pub button: Panel,
    pub chevron: Icon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComboHit {
    Text,
    Button,
}

fn button_bounds(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + bounds.width - INSET - BUTTON,
        y: bounds.y + (bounds.height - BUTTON) / 2.0,
        width: BUTTON,
        height: BUTTON,
    }
}

/// La casilla en `bounds`. `measure` da el ancho de un texto a 14 puntos.
pub fn combo_box(
    theme: &Theme,
    bounds: Rect,
    edit: &TextEdit,
    props: &ComboProps,
    measure: &dyn Fn(&str) -> f32,
) -> ComboParts {
    let text_area = Rect {
        width: bounds.width - BUTTON + CLEAR_ROOM,
        ..bounds
    };
    let mut field = text_field(
        theme,
        text_area,
        edit,
        &TextFieldProps {
            placeholder: props.placeholder,
            focused: props.focused,
            caret_visible: props.caret_visible,
        },
        measure,
    );
    field.clear = None;
    field.panel.bounds = bounds;
    field.panel.corner_radius = RADIUS;
    if let Some(ring) = field.ring.as_mut() {
        ring.bounds = Rect {
            x: bounds.x - RING,
            y: bounds.y - RING,
            width: bounds.width + RING * 2.0,
            height: bounds.height + RING * 2.0,
        };
        ring.corner_radius = RADIUS + RING;
    }
    let ink = theme.settings.row_text;
    let at = button_bounds(bounds);
    let tint = Color {
        alpha: if props.open { 48 } else { 24 },
        ..ink
    };
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 13.0,
        color: ink,
    };
    ComboParts {
        field,
        button: Panel {
            bounds: at,
            corner_radius: RADIUS - INSET,
            border_width: 0.0,
            tint,
            border: tint,
        },
        chevron: Icon {
            x: at.x + (BUTTON - 11.0) / 2.0,
            y: at.y + (BUTTON - 11.0) / 2.0,
            side: 11.0,
            image: Some(IconImage::Drawing(Arc::new(Drawing {
                shapes: vec![
                    line((20.0, 36.0), (50.0, 66.0)),
                    line((50.0, 66.0), (80.0, 36.0)),
                ],
            }))),
            placeholder: Color::rgba(0, 0, 0, 0),
            placeholder_radius: 0.0,
        },
    }
}

/// Qué hay bajo el punto.
pub fn combo_hit(bounds: Rect, x: f32, y: f32) -> Option<ComboHit> {
    let inside = x >= bounds.x
        && x < bounds.x + bounds.width
        && y >= bounds.y
        && y < bounds.y + bounds.height;
    inside.then(|| {
        if x >= button_bounds(bounds).x {
            ComboHit::Button
        } else {
            ComboHit::Text
        }
    })
}

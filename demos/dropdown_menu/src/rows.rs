//! Las acciones de muestra.

use dokka_dropdown_menu::DropdownRow;
use dokka_scene::{Color, Drawing, Shape};
use lucide_icons::Icon;

pub(crate) fn glyph(icon: Icon, color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::Glyph {
            glyph: char::from(icon),
            x: 50.0,
            y: 50.0,
            size: 100.0,
            color,
        }],
    }
}

fn rename(color: Color) -> Drawing {
    glyph(Icon::Pencil, color)
}
fn duplicate(color: Color) -> Drawing {
    glyph(Icon::Copy, color)
}
fn share(color: Color) -> Drawing {
    glyph(Icon::Share2, color)
}
fn trash(color: Color) -> Drawing {
    glyph(Icon::Trash2, color)
}

pub(crate) fn menu() -> Vec<DropdownRow> {
    vec![
        DropdownRow::item("Renombrar").icon(rename),
        DropdownRow::item("Duplicar").icon(duplicate),
        DropdownRow::item("Compartir").icon(share),
        DropdownRow::Separator,
        DropdownRow::item("Eliminar").icon(trash).destructive(),
    ]
}

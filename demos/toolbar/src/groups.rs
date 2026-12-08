//! Los botones de cada ventana de muestra.

use dokka_scene::{Color, Drawing, Shape};
use dokka_toolbar::{IconBuilder, ToolbarButton, ToolbarGroup, ToolbarSide};
use lucide_icons::Icon;

fn glyph(icon: Icon, color: Color) -> Drawing {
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

macro_rules! icons {
    ($($name:ident = $icon:ident),*) => {
        $(pub(crate) fn $name(color: Color) -> Drawing {
            glyph(Icon::$icon, color)
        })*
    };
}

icons!(
    back = ChevronLeft,
    forward = ChevronRight,
    grid = LayoutGrid,
    list = List,
    share = Share,
    tag = Tag,
    dots = Ellipsis,
    compose = SquarePen,
    format = CaseSensitive,
    checklist = ListChecks,
    table = Table,
    attach = Paperclip,
    pin = Pin,
    copy = Copy,
    info = Info,
    trash = Trash2,
    folder = Folder
);

/// Qué ventana se muestra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Window {
    Files,
    Notes,
}

fn group(side: ToolbarSide, buttons: Vec<ToolbarButton>) -> ToolbarGroup {
    ToolbarGroup { side, buttons }
}

fn button(label: &str, icon: IconBuilder) -> ToolbarButton {
    ToolbarButton::new(label, icon)
}

/// Los grupos de `window`. `deeper` es haber entrado en la carpeta.
pub(crate) fn of(window: Window, deeper: bool, as_list: bool) -> Vec<ToolbarGroup> {
    use ToolbarSide::{Leading, Trailing};
    match window {
        Window::Files => vec![
            group(
                Leading,
                vec![
                    button("Atrás", back).disabled(!deeper),
                    button("Adelante", forward).disabled(deeper),
                ],
            ),
            group(
                Trailing,
                vec![
                    button("Iconos", grid).selected(!as_list),
                    button("Lista", list).selected(as_list),
                ],
            ),
            group(
                Trailing,
                vec![
                    button("Compartir", share),
                    button("Etiquetas", tag),
                    button("Más acciones", dots).menu(),
                ],
            ),
        ],
        Window::Notes => vec![
            group(Leading, vec![button("Atrás", back)]),
            group(Trailing, vec![button("Nueva nota", compose)]),
            group(
                Trailing,
                vec![
                    button("Formato", format),
                    button("Lista de tareas", checklist),
                    button("Tabla", table),
                    button("Adjuntar", attach),
                ],
            ),
            group(
                Trailing,
                vec![button("Compartir", share), button("Más acciones", dots)],
            ),
        ],
    }
}

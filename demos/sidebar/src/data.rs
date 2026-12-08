//! Lo que lleva cada barra de muestra.

use std::sync::Arc;

use dokka_icons::{
    settings_about_icon, settings_appearance_icon, settings_dock_icon, settings_general_icon,
    settings_launchpad_icon, settings_menubar_icon, settings_shortcuts_icon, settings_taskbar_icon,
};
use dokka_scene::{Color, Drawing, Shape};
use dokka_sidebar::{SidebarItem, SidebarSection};
use dokka_theme::{Theme, settings as measures};
use lucide_icons::Icon;

const WHITE: Color = Color::rgba(255, 255, 255, 255);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Case {
    #[default]
    Files,
    Notes,
    Settings,
}

fn glyph(icon: Icon, color: Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![Shape::Glyph {
            glyph: icon.unicode(),
            x: 50.0,
            y: 50.0,
            size: 96.0,
            color,
        }],
    })
}

fn row(id: usize, label: &str, icon: Icon, accent: Color) -> SidebarItem {
    SidebarItem {
        id,
        label: label.to_owned(),
        icon: Some(glyph(icon, accent)),
        selected_icon: Some(glyph(icon, WHITE)),
        ..SidebarItem::default()
    }
}

fn counted(mut item: SidebarItem, count: &str) -> SidebarItem {
    item.count = count.to_owned();
    item
}

fn group(title: &str, items: Vec<SidebarItem>) -> SidebarSection {
    SidebarSection {
        title: title.to_owned(),
        items,
        ..SidebarSection::default()
    }
}

fn files(accent: Color) -> Vec<SidebarSection> {
    let row = |id, label, icon| row(id, label, icon, accent);
    vec![
        group(
            "Favoritos",
            vec![
                row(0, "Recientes", Icon::Clock),
                row(1, "Aplicaciones", Icon::LayoutGrid),
                row(2, "Escritorio", Icon::Monitor),
                row(3, "Documentos", Icon::FileText),
                row(4, "Descargas", Icon::Download),
                row(5, "Imágenes", Icon::Image),
                row(6, "Música", Icon::Music),
            ],
        ),
        group(
            "Nube",
            vec![
                row(7, "Mi nube", Icon::Cloud),
                row(8, "Compartido", Icon::Users),
            ],
        ),
        group(
            "Ubicaciones",
            vec![
                row(9, "Este equipo", Icon::Laptop),
                row(10, "Disco externo", Icon::HardDrive),
                row(11, "Red", Icon::Globe),
                row(12, "Papelera", Icon::Trash2),
            ],
        ),
    ]
}

fn notes(accent: Color) -> Vec<SidebarSection> {
    let folder = |id, label, count| counted(row(id, label, Icon::Folder, accent), count);
    let parent = |id, label, count, children| SidebarItem {
        children,
        open: id == 2,
        ..folder(id, label, count)
    };
    vec![
        group(
            "En la nube",
            vec![
                counted(row(0, "Todas las notas", Icon::Inbox, accent), "42"),
                folder(1, "Notas", "12"),
                parent(
                    2,
                    "Trabajo",
                    "15",
                    vec![folder(3, "Reuniones", "9"), folder(4, "Ideas", "6")],
                ),
                parent(
                    5,
                    "Personal",
                    "11",
                    vec![folder(6, "Viajes", "4"), folder(7, "Recetas", "7")],
                ),
                counted(row(8, "Eliminadas", Icon::Trash2, accent), "4"),
            ],
        ),
        group(
            "Etiquetas",
            vec![
                counted(row(9, "importante", Icon::Hash, accent), "3"),
                counted(row(10, "pendiente", Icon::Hash, accent), "8"),
            ],
        ),
    ]
}

/// Cuadrado de color de una sección de Ajustes, en un lienzo de 100.
fn badge(color: Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![Shape::RoundedRect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
            radius: measures::BADGE_CANVAS_RADIUS,
            color,
        }],
    })
}

fn settings(theme: &Theme) -> Vec<SidebarSection> {
    let names = [
        "General",
        "Dock",
        "Launchpad",
        "Barra de menús",
        "Apariencia",
        "Barra de tareas",
        "Atajos",
        "Acerca de",
    ];
    let glyphs = [
        settings_general_icon(WHITE),
        settings_dock_icon(WHITE),
        settings_launchpad_icon(WHITE),
        settings_menubar_icon(WHITE),
        settings_appearance_icon(WHITE),
        settings_taskbar_icon(WHITE),
        settings_shortcuts_icon(WHITE),
        settings_about_icon(WHITE),
    ];
    let items = names
        .iter()
        .zip(glyphs)
        .zip(theme.settings.badge)
        .enumerate()
        .map(|(id, ((name, icon), color))| SidebarItem {
            id,
            label: (*name).to_owned(),
            icon: Some(Arc::new(icon)),
            badge: Some(badge(color)),
            ..SidebarItem::default()
        })
        .collect();
    vec![group("", items)]
}

pub(crate) fn sections(case: Case, theme: &Theme) -> Vec<SidebarSection> {
    // Sobre cristal oscuro los iconos necesitan un azul más claro.
    let accent = if theme.settings.row_text.red > 128 {
        Color::rgba(86, 170, 255, 255)
    } else {
        theme.settings.selection
    };
    match case {
        Case::Files => files(accent),
        Case::Notes => notes(accent),
        Case::Settings => settings(theme),
    }
}

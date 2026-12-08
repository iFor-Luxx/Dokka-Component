//! Lo que llevan la lista y las tablas de muestra.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Shape};
use dokka_table::{Accessory, ListRow, ListSection, TableCell, TableColumn, TableRow};
use lucide_icons::Icon;

const WHITE: Color = Color::rgba(255, 255, 255, 255);
const BLUE: Color = Color::rgba(40, 150, 245, 255);
const GREEN: Color = Color::rgba(60, 190, 100, 255);
const ORANGE: Color = Color::rgba(245, 150, 40, 255);
const PINK: Color = Color::rgba(235, 80, 130, 255);
const GRAY: Color = Color::rgba(140, 140, 150, 255);

fn shape(icon: Icon, color: Color, size: f32) -> Shape {
    Shape::Glyph {
        glyph: icon.unicode(),
        x: 50.0,
        y: 50.0,
        size,
        color,
    }
}

fn glyph(icon: Icon, color: Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![shape(icon, color, 96.0)],
    })
}

/// Cuadrado de color con su símbolo, como en Ajustes.
fn badge(icon: Icon, color: Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![
            Shape::RoundedRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
                radius: 25.0,
                color,
            },
            shape(icon, WHITE, 62.0),
        ],
    })
}

pub(crate) fn list() -> Vec<ListSection> {
    let row = |id, label: &str, icon, color, accessory| ListRow {
        id,
        label: label.to_owned(),
        icon: Some(badge(icon, color)),
        accessory,
    };
    let sound = |id, label: &str, chosen| ListRow {
        id,
        label: label.to_owned(),
        icon: None,
        accessory: if chosen {
            Accessory::Check
        } else {
            Accessory::None
        },
    };
    let value = |text: &str| Accessory::Value(text.to_owned());
    vec![
        ListSection {
            header: String::new(),
            footer: String::new(),
            rows: vec![
                row(0, "Wi-Fi", Icon::Wifi, BLUE, value("Casa")),
                row(1, "Bluetooth", Icon::Bluetooth, BLUE, value("Activado")),
                row(2, "Red", Icon::Globe, BLUE, Accessory::Chevron),
            ],
        },
        ListSection {
            header: "Sistema".to_owned(),
            footer: String::new(),
            rows: vec![
                row(3, "General", Icon::Settings, GRAY, Accessory::Chevron),
                row(4, "Notificaciones", Icon::Bell, PINK, Accessory::Chevron),
                row(5, "Batería", Icon::BatteryFull, GREEN, value("82 %")),
            ],
        },
        ListSection {
            header: "Sonido de alerta".to_owned(),
            footer: "Suena cuando algo necesita tu atención.".to_owned(),
            rows: vec![
                sound(6, "Cristal", true),
                sound(7, "Burbuja", false),
                sound(8, "Pulso", false),
            ],
        },
    ]
}

#[derive(Clone, Copy)]
enum Kind {
    Folder,
    Document,
    Image,
    Sheet,
    Music,
    Video,
    Archive,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Folder => "Carpeta",
            Self::Document => "Documento",
            Self::Image => "Imagen",
            Self::Sheet => "Hoja de cálculo",
            Self::Music => "Audio",
            Self::Video => "Vídeo",
            Self::Archive => "Archivo ZIP",
        }
    }

    fn icon(self) -> (Icon, Color) {
        match self {
            Self::Folder => (Icon::Folder, BLUE),
            Self::Document => (Icon::FileText, GRAY),
            Self::Image => (Icon::Image, GREEN),
            Self::Sheet => (Icon::Table, GREEN),
            Self::Music => (Icon::Music, PINK),
            Self::Video => (Icon::Film, ORANGE),
            Self::Archive => (Icon::FileArchive, GRAY),
        }
    }
}

const MONTHS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

fn size_text(kilobytes: i64) -> String {
    match kilobytes {
        0 => "--".to_owned(),
        1..1000 => format!("{kilobytes} KB"),
        1000..1_000_000 => format!("{:.1} MB", kilobytes as f32 / 1000.0).replace('.', ","),
        _ => format!("{:.1} GB", kilobytes as f32 / 1_000_000.0).replace('.', ","),
    }
}

/// Una fila: nombre, fecha (día y mes de 2026), tamaño y clase.
fn file(id: usize, name: &str, kind: Kind, day: i64, month: usize, size: i64) -> TableRow {
    let cell = |text: String, order| TableCell { text, order };
    let (icon, color) = kind.icon();
    let when = format!("{day} {} 2026", MONTHS.get(month - 1).unwrap_or(&""));
    TableRow {
        id,
        cells: vec![
            cell(name.to_owned(), None),
            cell(when, Some(month as i64 * 100 + day)),
            cell(size_text(size), Some(size)),
            cell(kind.name().to_owned(), None),
        ],
        icon: Some(glyph(icon, color)),
        selected_icon: Some(glyph(icon, WHITE)),
        children: Vec::new(),
        open: false,
    }
}

pub(crate) fn files() -> Vec<TableRow> {
    use Kind::{Archive, Document, Folder, Image, Music, Sheet, Video};
    vec![
        file(0, "Facturas", Folder, 2, 12, 0),
        file(1, "Proyectos", Folder, 28, 11, 0),
        file(2, "Informe anual.pdf", Document, 5, 12, 2400),
        file(3, "Presupuesto.xlsx", Sheet, 30, 11, 86),
        file(4, "Notas de la reunión.txt", Document, 7, 12, 4),
        file(5, "Portada.png", Image, 18, 10, 5300),
        file(6, "Vacaciones en la costa.mov", Video, 3, 8, 1_400_000),
        file(7, "Entrevista.mp3", Music, 21, 9, 18_200),
        file(8, "Copia de seguridad.zip", Archive, 1, 11, 640_000),
        file(9, "Logotipo.svg", Image, 12, 6, 22),
        file(10, "Contrato.pdf", Document, 15, 3, 310),
        file(11, "Inventario.xlsx", Sheet, 9, 7, 145),
        file(12, "Cartel del evento.jpg", Image, 24, 11, 3100),
        file(13, "Guion.docx", Document, 6, 12, 58),
        file(14, "Ambiente.wav", Music, 11, 5, 42_000),
        file(15, "Presentación.pdf", Document, 27, 10, 7800),
        file(16, "Gastos del viaje.xlsx", Sheet, 4, 9, 37),
        file(17, "Boceto.png", Image, 19, 2, 1200),
    ]
}

pub(crate) fn tree() -> Vec<TableRow> {
    use Kind::{Document, Folder, Image, Music, Sheet};
    let folder = |id, name, day, open, children| TableRow {
        open,
        children,
        ..file(id, name, Folder, day, 12, 0)
    };
    vec![
        folder(
            0,
            "Diseño",
            6,
            true,
            vec![
                folder(
                    1,
                    "Iconos",
                    4,
                    true,
                    vec![
                        file(2, "carpeta.svg", Image, 4, 12, 3),
                        file(3, "papelera.svg", Image, 2, 12, 4),
                    ],
                ),
                file(4, "Portada.png", Image, 5, 12, 5300),
                file(5, "Colores.pdf", Document, 1, 12, 220),
            ],
        ),
        folder(
            6,
            "Documentación",
            3,
            false,
            vec![
                file(7, "Guía de inicio.pdf", Document, 3, 12, 940),
                file(8, "Cambios.txt", Document, 3, 12, 12),
            ],
        ),
        folder(
            9,
            "Medios",
            2,
            false,
            vec![
                file(10, "Intro.mp3", Music, 2, 12, 3600),
                file(11, "Aviso.wav", Music, 2, 12, 190),
            ],
        ),
        file(12, "Presupuesto.xlsx", Sheet, 7, 12, 86),
        file(13, "Léeme.txt", Document, 1, 12, 2),
    ]
}

/// Las columnas, repartidas en `width`. El árbol no lleva la de clase.
pub(crate) fn columns(tree: bool, width: f32) -> Vec<TableColumn> {
    let column = |title: &str, share: f32, end| TableColumn {
        title: title.to_owned(),
        width: (width * share).round(),
        end,
    };
    if tree {
        vec![
            column("Nombre", 0.56, false),
            column("Modificado", 0.26, false),
            column("Tamaño", 0.18, true),
        ]
    } else {
        vec![
            column("Nombre", 0.42, false),
            column("Modificado", 0.2, false),
            column("Tamaño", 0.16, true),
            column("Clase", 0.22, false),
        ]
    }
}

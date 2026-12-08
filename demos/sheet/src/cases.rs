//! Lo que dice cada hoja de muestra.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, IconImage, Shape};
use dokka_sheet::{SheetButton, SheetItem, SheetRole};
use lucide_icons::Icon;

use crate::state::SheetDemo;

pub(crate) const FOLDERS: [&str; 3] = ["Documentos", "Escritorio", "Descargas"];
pub(crate) const USES: [&str; 3] = ["Personal", "Trabajo", "Estudios"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Case {
    #[default]
    Save,
    News,
    Steps,
    Bottom,
}

impl Case {
    /// El botón de la ventana que la vuelve a abrir.
    pub(crate) fn opener(self) -> &'static str {
        match self {
            Self::Save => "Guardar…",
            Self::News => "Ver novedades",
            Self::Steps => "Añadir cuenta…",
            Self::Bottom => "Compartir…",
        }
    }
}

pub(crate) struct Sample<'a> {
    pub title: &'static str,
    pub body: String,
    pub items: Vec<SheetItem<'a>>,
    pub buttons: Vec<SheetButton<'static>>,
}

fn icon(glyph: Icon) -> IconImage {
    IconImage::Drawing(Arc::new(Drawing {
        shapes: vec![Shape::Glyph {
            glyph: glyph.unicode(),
            x: 50.0,
            y: 50.0,
            size: 92.0,
            color: Color::rgba(0, 122, 255, 255),
        }],
    }))
}

const CANCEL: SheetButton<'static> = SheetButton::new("Cancelar", SheetRole::Cancel);
const BACK: SheetButton<'static> = SheetButton::new("Atrás", SheetRole::Back);

fn next(label: &'static str, enabled: bool) -> SheetButton<'static> {
    SheetButton {
        enabled,
        ..SheetButton::new(label, SheetRole::Default)
    }
}

impl SheetDemo {
    pub(crate) fn sample(&self) -> Sample<'_> {
        let named = !self.name.text().trim().is_empty();
        let switch = |index: usize, label| SheetItem::Switch {
            label,
            on: self.switches.get(index).is_some_and(|lens| lens.is_on()),
        };
        match (self.case, self.step) {
            (Case::Bottom, _) => Sample {
                title: "Compartir álbum",
                body: "Cualquiera con el enlace podrá ver estas fotos.".to_owned(),
                items: vec![
                    switch(0, "Permitir comentarios"),
                    switch(1, "Permitir descargas"),
                    switch(2, "Avisarme de fotos nuevas"),
                ],
                buttons: vec![CANCEL, next("Copiar enlace", true)],
            },
            (Case::Save, _) => Sample {
                title: "Guardar",
                body: String::new(),
                items: vec![
                    SheetItem::Field {
                        label: "Nombre:",
                        edit: &self.name,
                        placeholder: "Sin título",
                    },
                    SheetItem::Choice {
                        label: "Carpeta:",
                        value: FOLDERS.get(self.folder).copied().unwrap_or_default(),
                    },
                    SheetItem::Check {
                        label: "Ocultar la extensión",
                        checked: self.hide,
                    },
                ],
                buttons: vec![CANCEL, next("Guardar", named)],
            },
            (Case::News, _) => Sample {
                title: "Novedades de Notas",
                body: String::new(),
                items: vec![
                    SheetItem::Feature {
                        icon: icon(Icon::Watch),
                        title: "Notas en el reloj",
                        body: "Consulta todas tus notas desde la muñeca.",
                    },
                    SheetItem::Feature {
                        icon: icon(Icon::AudioLines),
                        title: "Transcripción de llamadas",
                        body: "Guarda una llamada como texto y audio, y lee después su resumen.",
                    },
                    SheetItem::Feature {
                        icon: icon(Icon::Share),
                        title: "Exportar e importar Markdown",
                        body: "Guarda y descarga tus notas como archivos Markdown.",
                    },
                ],
                buttons: vec![next("Continuar", true)],
            },
            (Case::Steps, 0) => Sample {
                title: "Nueva cuenta",
                body: "Elige para qué vas a usarla.".to_owned(),
                items: USES
                    .iter()
                    .enumerate()
                    .map(|(index, label)| SheetItem::Radio {
                        label,
                        selected: self.usage == index,
                    })
                    .collect(),
                buttons: vec![CANCEL, next("Continuar", true)],
            },
            (Case::Steps, 1) => Sample {
                title: "Ponle un nombre",
                body: "Así la reconocerás en la lista de cuentas.".to_owned(),
                items: vec![SheetItem::Field {
                    label: "Nombre:",
                    edit: &self.name,
                    placeholder: "Mi cuenta",
                }],
                buttons: vec![BACK, next("Continuar", named)],
            },
            (Case::Steps, _) => Sample {
                title: "Todo listo",
                body: format!(
                    "La cuenta «{}» se creará para uso {}.",
                    self.name.text().trim(),
                    USES.get(self.usage)
                        .copied()
                        .unwrap_or_default()
                        .to_lowercase()
                ),
                items: Vec::new(),
                buttons: vec![BACK, next("Crear", true)],
            },
        }
    }

    /// La fila con el campo de texto, si la hoja tiene.
    pub(crate) fn field(&self) -> Option<usize> {
        match (self.case, self.step) {
            (Case::Save, _) | (Case::Steps, 1) => Some(0),
            _ => None,
        }
    }
}

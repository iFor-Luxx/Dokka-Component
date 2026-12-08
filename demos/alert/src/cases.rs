//! Las tres alertas de muestra.

use std::sync::Arc;

use dokka_alert::{AlertButton, AlertRole};
use dokka_scene::{Color, Drawing, IconImage, Shape};
use lucide_icons::Icon;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Case {
    #[default]
    Confirm,
    Destructive,
    Password,
}

pub(crate) struct Sample {
    pub title: &'static str,
    pub body: &'static str,
    pub check: &'static str,
    pub buttons: [AlertButton<'static>; 2],
    /// El botón de la ventana que la vuelve a abrir.
    pub opener: &'static str,
}

const CANCEL: AlertButton<'static> = AlertButton::new("Cancelar", AlertRole::Cancel);

impl Case {
    pub(crate) fn sample(self) -> Sample {
        match self {
            Self::Confirm => Sample {
                title: "¿Guardar los cambios de «Informe»?",
                body: "Si no los guardas, se perderán al cerrar el documento.",
                check: "",
                buttons: [CANCEL, AlertButton::new("Guardar", AlertRole::Default)],
                opener: "Cerrar documento…",
            },
            Self::Destructive => Sample {
                title: "¿Eliminar «Fotos del viaje»?",
                body: "La carpeta se eliminará de inmediato. No se puede deshacer.",
                check: "No volver a preguntar",
                buttons: [CANCEL, AlertButton::new("Eliminar", AlertRole::Destructive)],
                opener: "Eliminar carpeta…",
            },
            Self::Password => Sample {
                title: "Introduce tu contraseña",
                body: "Se necesita para cambiar los ajustes de red.",
                check: "",
                buttons: [CANCEL, AlertButton::new("Desbloquear", AlertRole::Default)],
                opener: "Cambiar ajustes…",
            },
        }
    }

    pub(crate) fn icon(self) -> IconImage {
        let (color, glyph) = match self {
            Self::Confirm => (Color::rgba(255, 159, 10, 255), Icon::FileText),
            Self::Destructive => (Color::rgba(30, 140, 250, 255), Icon::Folder),
            Self::Password => (Color::rgba(99, 99, 108, 255), Icon::Lock),
        };
        IconImage::Drawing(Arc::new(Drawing {
            shapes: vec![
                Shape::RoundedRect {
                    x: 8.0,
                    y: 8.0,
                    width: 84.0,
                    height: 84.0,
                    radius: 20.0,
                    color,
                },
                Shape::Glyph {
                    glyph: glyph.unicode(),
                    x: 50.0,
                    y: 50.0,
                    size: 48.0,
                    color: Color::rgba(255, 255, 255, 255),
                },
            ],
        }))
    }
}

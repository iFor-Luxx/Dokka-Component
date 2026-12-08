//! Resultados de ejemplo.

use std::sync::Arc;

use dokka_scene::Bitmap;
use dokka_spotlight::{SpotlightCategory, SpotlightItem};

/// (nombre, archivo en `public/demos/iconos/`).
pub(crate) const APPS: [(&str, &str); 5] = [
    ("Chrome", "google-chrome"),
    ("Figma", "figma"),
    ("Slack", "slack"),
    ("Spotify", "spotify"),
    ("Telegram", "telegram"),
];

/// (categoría, nombre, detalle).
const REST: [(SpotlightCategory, &str, &str); 11] = [
    (
        SpotlightCategory::Files,
        "Horario de clases.pdf",
        "Documentos",
    ),
    (
        SpotlightCategory::Files,
        "Informe trimestral.pdf",
        "Documentos",
    ),
    (
        SpotlightCategory::Files,
        "Notas de la reunión.md",
        "Escritorio",
    ),
    (SpotlightCategory::Files, "Presupuesto.xlsx", "Descargas"),
    (SpotlightCategory::People, "Ana Torres", "ana@ejemplo.com"),
    (
        SpotlightCategory::People,
        "Carlos Ruiz",
        "carlos@ejemplo.com",
    ),
    (
        SpotlightCategory::People,
        "María López",
        "maria@ejemplo.com",
    ),
    (SpotlightCategory::Actions, "Crear nota", "Notas"),
    (SpotlightCategory::Actions, "Enviar mensaje", "Mensajes"),
    (SpotlightCategory::Actions, "Iniciar temporizador", "Reloj"),
    (SpotlightCategory::Actions, "Silenciar sonido", "Sistema"),
];

pub(crate) fn items(images: &[Option<Arc<Bitmap>>]) -> Vec<SpotlightItem> {
    let apps = APPS
        .iter()
        .enumerate()
        .map(|(index, (name, _))| SpotlightItem {
            name: (*name).to_owned(),
            detail: "Aplicación".to_owned(),
            category: SpotlightCategory::Apps,
            image: images.get(index).and_then(Clone::clone),
        });
    let rest = REST.iter().map(|(category, name, detail)| SpotlightItem {
        name: (*name).to_owned(),
        detail: (*detail).to_owned(),
        category: *category,
        image: None,
    });
    apps.chain(rest).collect()
}

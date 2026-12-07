//! Resultados de ejemplo.

use std::sync::Arc;

use dokka_scene::Bitmap;
use dokka_search_panel::{SearchCategory, SearchPanelItem};

/// (nombre, archivo en `public/demos/iconos/`).
pub(crate) const APPS: [(&str, &str); 5] = [
    ("Chrome", "google-chrome"),
    ("Figma", "figma"),
    ("Slack", "slack"),
    ("Spotify", "spotify"),
    ("Telegram", "telegram"),
];

/// (categoría, nombre, detalle).
const REST: [(SearchCategory, &str, &str); 11] = [
    (SearchCategory::Files, "Horario de clases.pdf", "Documentos"),
    (
        SearchCategory::Files,
        "Informe trimestral.pdf",
        "Documentos",
    ),
    (
        SearchCategory::Files,
        "Notas de la reunión.md",
        "Escritorio",
    ),
    (SearchCategory::Files, "Presupuesto.xlsx", "Descargas"),
    (SearchCategory::People, "Ana Torres", "ana@ejemplo.com"),
    (SearchCategory::People, "Carlos Ruiz", "carlos@ejemplo.com"),
    (SearchCategory::People, "María López", "maria@ejemplo.com"),
    (SearchCategory::Actions, "Crear nota", "Notas"),
    (SearchCategory::Actions, "Enviar mensaje", "Mensajes"),
    (SearchCategory::Actions, "Iniciar temporizador", "Reloj"),
    (SearchCategory::Actions, "Silenciar sonido", "Sistema"),
];

pub(crate) fn items(images: &[Option<Arc<Bitmap>>]) -> Vec<SearchPanelItem> {
    let apps = APPS
        .iter()
        .enumerate()
        .map(|(index, (name, _))| SearchPanelItem {
            name: (*name).to_owned(),
            detail: "Aplicación".to_owned(),
            category: SearchCategory::Apps,
            image: images.get(index).and_then(Clone::clone),
        });
    let rest = REST.iter().map(|(category, name, detail)| SearchPanelItem {
        name: (*name).to_owned(),
        detail: (*detail).to_owned(),
        category: *category,
        image: None,
    });
    apps.chain(rest).collect()
}

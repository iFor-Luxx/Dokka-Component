//! App en segundo plano: nombre ya limpio e icono real, si lo hay.

use std::sync::Arc;

use dokka_model::TrayItemId;
use dokka_scene::Bitmap;

/// Una fila del panel: nombre para mostrar e icono real de la bandeja.
#[derive(Debug, Clone)]
pub struct BackgroundApp {
    /// Con qué la reconoce tu aplicación.
    pub id: TrayItemId,
    /// Nombre que se muestra.
    pub name: String,
    /// Su icono, si se tiene.
    pub icon: Option<Arc<Bitmap>>,
}

impl BackgroundApp {
    pub fn new(id: TrayItemId, name: impl Into<String>, icon: Option<Arc<Bitmap>>) -> Self {
        Self {
            id,
            name: name.into(),
            icon,
        }
    }
}

/// Qué se pulsó.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundHit {
    /// La fila: abrir la app.
    Row(TrayItemId),
    /// Su X: salir de la app.
    Quit(TrayItemId),
}

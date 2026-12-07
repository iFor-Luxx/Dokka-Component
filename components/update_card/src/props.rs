//! Datos de la tarjeta de actualización, sin saber de dónde vienen.

use dokka_model::Version;

/// Lo que pinta la tarjeta: la app, la versión avisada y si es de prueba.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateCardProps<'a> {
    /// Nombre de tu app, para el título.
    pub app_name: &'a str,
    /// Versión avisada.
    pub version: Version,
    /// Es una versión de prueba.
    pub is_test: bool,
}

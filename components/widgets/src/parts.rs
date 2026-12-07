use dokka_scene::{Icon, Panel, Text};

/// Lo que se dibuja dentro de la tarjeta, en este orden.
#[derive(Debug, Clone, Default)]
pub struct WidgetParts {
    /// Fondos y líneas.
    pub panels: Vec<Panel>,
    /// Dibujos.
    pub icons: Vec<Icon>,
    /// Textos, pensados para centrarse por su altura de mayúsculas.
    pub texts: Vec<Text>,
}

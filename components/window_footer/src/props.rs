use dokka_button::ButtonStyle;

/// Botón del pie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FooterControl {
    /// El de la derecha.
    Primary,
    /// El que está a su izquierda.
    Secondary,
}

/// Lo que necesita el pie.
#[derive(Debug, Clone, Copy, Default)]
pub struct FooterProps<'a> {
    /// Aviso pequeño; vacío si no hay.
    pub hint: &'a str,
    /// Texto del botón principal; `None` si no hay.
    pub primary: Option<&'a str>,
    /// Texto del botón secundario; `None` si no hay.
    pub secondary: Option<&'a str>,
    /// Tono del botón principal.
    pub primary_style: ButtonStyle,
    /// Botón con el cursor encima.
    pub hovered: Option<FooterControl>,
    /// Botón que se está pulsando.
    pub pressed: Option<FooterControl>,
}

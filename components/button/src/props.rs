/// Tono del botón.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Azul: la acción principal.
    #[default]
    Accent,
    /// Gris: la acción secundaria, como "Cancelar".
    Muted,
    /// Rojo: borrar o desinstalar.
    Danger,
}

/// Tamaño del botón.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// El del pie de una ventana.
    #[default]
    Regular,
    /// El de una pantalla de bienvenida.
    Large,
    /// El de un aviso o advertencia: píldora ancha, para apilar.
    Alert,
}

/// Lo que necesita el botón.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ButtonProps<'a> {
    /// Texto centrado.
    pub label: &'a str,
    /// Tono.
    pub style: ButtonStyle,
    /// Tamaño.
    pub size: ButtonSize,
    /// El cursor está encima.
    pub hovered: bool,
    /// Se está pulsando.
    pub pressed: bool,
}

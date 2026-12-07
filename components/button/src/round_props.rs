/// Qué dibujo lleva dentro.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RoundGlyph {
    /// Una X para cerrar.
    #[default]
    Close,
    /// Un chevrón para volver.
    Back,
}

/// Lo que necesita el botón redondo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoundButtonProps {
    /// Dibujo.
    pub glyph: RoundGlyph,
    /// El cursor está encima.
    pub hovered: bool,
    /// Se está pulsando.
    pub pressed: bool,
}

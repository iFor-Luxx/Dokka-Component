/// Pasos entre silencio y el máximo: cada pulsación mueve uno.
pub const VOLUME_HUD_STEPS: u8 = 16;

/// Aspecto del indicador.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HudStyle {
    /// Nombre del altavoz y barra continua, bajo su icono de la barra de menús.
    #[default]
    GoldenGate,
    /// Cuadrado con el altavoz grande y 16 cuadritos, abajo en el centro.
    Classic,
}

/// Datos del indicador.
#[derive(Debug, Clone, Copy)]
pub struct VolumeHudProps<'a> {
    /// Aspecto.
    pub style: HudStyle,
    /// Volumen de 0 a 1.
    pub level: f32,
    /// Silenciado: la barra se vacía y el altavoz sale tachado.
    pub muted: bool,
    /// Nombre del altavoz; solo lo muestra el estilo Golden Gate.
    pub device: &'a str,
}

impl VolumeHudProps<'_> {
    /// El nivel que dibuja la barra.
    pub(crate) fn shown(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            self.level.clamp(0.0, 1.0)
        }
    }
}

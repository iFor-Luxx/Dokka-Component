/// Aspecto del segmentado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SegmentedStyle {
    /// Cápsula gris con la elegida en blanco, como en los ajustes.
    #[default]
    Gray,
    /// Pestañas sobre una cápsula de cristal, con la elegida en gris.
    Tabs,
    /// La elegida rellena de color.
    Fill,
}

/// Segmentado estilo Tahoe.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SegmentedProps {
    /// Textos de cada segmento, en orden de izquierda a derecha.
    pub options: Vec<String>,
    /// Índice elegido (0 al primero). La isla traduce a su ajuste.
    pub selected: usize,
    /// Aspecto.
    pub style: SegmentedStyle,
}

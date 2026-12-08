use dokka_window_controls::TrafficButton;

/// Clase de ventana.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowStyle {
    /// Con barra de herramientas: franja alta y título a la izquierda.
    #[default]
    Toolbar,
    /// Solo título, centrado.
    Title,
    /// Ventanita auxiliar, como la de Colores: no se minimiza.
    Panel,
}

/// De qué macOS toma la esquina.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowCorner {
    /// 26 con barra de herramientas y menos con solo título.
    #[default]
    Tahoe,
    /// 20 en todas.
    GoldenGate,
}

/// Cómo está la ventana.
#[derive(Debug, Clone, Copy)]
pub struct WindowProps<'a> {
    pub title: &'a str,
    pub style: WindowStyle,
    pub corner: WindowCorner,
    /// La ventana que recibe el teclado; si no, se apaga.
    pub active: bool,
    /// El cursor está sobre los semáforos: muestran sus símbolos.
    pub over_controls: bool,
}

impl Default for WindowProps<'_> {
    fn default() -> Self {
        Self {
            title: "",
            style: WindowStyle::default(),
            corner: WindowCorner::default(),
            active: true,
            over_controls: false,
        }
    }
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowHit {
    /// Un semáforo.
    Control(TrafficButton),
    /// La franja de arriba: arrastrar mueve la ventana.
    Drag,
    /// La esquina inferior derecha: arrastrar la agranda.
    Resize,
}

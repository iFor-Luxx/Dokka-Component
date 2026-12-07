use dokka_model::NoteLine;
use dokka_window_footer::FooterControl;

/// Qué está pasando con la actualización.
#[derive(Debug, Clone, Copy, Default)]
pub enum UpdateState<'a> {
    /// Preguntando si hay una versión nueva.
    #[default]
    Checking,
    /// Hay una versión lista para instalar.
    Available {
        /// Versión nueva.
        version: &'a str,
        /// Tamaño ya formateado, como "8,8 MB".
        size: &'a str,
        /// Novedades.
        notes: &'a [NoteLine],
        /// Es una versión de prueba.
        is_test: bool,
    },
    /// Bajando la versión nueva.
    Downloading {
        /// Versión nueva.
        version: &'a str,
        /// Avance en texto, como "3,1 MB de 8,8 MB".
        detail: &'a str,
        /// Avance de 0 a 1.
        fraction: f32,
    },
    /// Instalando lo descargado.
    Installing,
    /// No hay nada nuevo.
    UpToDate,
    /// Algo salió mal.
    Failed {
        /// Qué pasó, en una frase.
        reason: &'a str,
    },
}

/// Lo que necesita la ventana.
#[derive(Debug, Clone, Copy, Default)]
pub struct UpdateWindowProps<'a> {
    /// Nombre de tu aplicación.
    pub app_name: &'a str,
    /// Versión instalada.
    pub current: &'a str,
    /// Estado.
    pub state: UpdateState<'a>,
    /// Desplazamiento de las novedades.
    pub scroll: f32,
    /// El cursor está sobre el botón rojo de cerrar.
    pub close_hovered: bool,
    /// Botón del pie con el cursor encima.
    pub hovered: Option<FooterControl>,
    /// Botón del pie que se está pulsando.
    pub pressed: Option<FooterControl>,
}

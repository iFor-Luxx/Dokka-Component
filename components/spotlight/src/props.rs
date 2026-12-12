use std::sync::Arc;

use dokka_liquid::Bud;
use dokka_scene::Bitmap;

/// Qué clase de cosa es un resultado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SpotlightCategory {
    #[default]
    Apps,
    Files,
    People,
    Actions,
}

impl SpotlightCategory {
    /// Todas, en el orden en que se muestran.
    pub const ALL: [Self; 4] = [Self::Apps, Self::Files, Self::People, Self::Actions];

    /// Nombre que se ve en las etiquetas.
    pub fn label(self) -> &'static str {
        match self {
            Self::Apps => "Apps",
            Self::Files => "Archivos",
            Self::People => "Personas",
            Self::Actions => "Acciones",
        }
    }
}

/// Un resultado.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpotlightItem {
    pub name: String,
    /// Línea pequeña bajo el nombre; vacía si no hay.
    pub detail: String,
    pub category: SpotlightCategory,
    /// Icono ya resuelto; sin él se dibuja el de su categoría.
    pub image: Option<Arc<Bitmap>>,
}

/// Lo que necesita el buscador.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpotlightProps {
    /// Lo escrito.
    pub query: String,
    /// Resultados ya filtrados en su orden; se muestran los 6 primeros.
    pub results: Vec<SpotlightItem>,
    /// Fila resaltada con flechas o cursor.
    pub highlighted: Option<usize>,
    /// Categoría elegida como filtro.
    pub category: Option<SpotlightCategory>,
    /// Acceso o etiqueta bajo el cursor (o con el foco del teclado).
    pub hovered: Option<SpotlightCategory>,
    /// Los accesos redondos: brotan de la barra cuando se queda vacía.
    pub buttons: Bud,
    /// Alto actual de la tarjeta mientras crece o se encoge; 0 usa el definitivo.
    /// Para encoger, deja los resultados anteriores hasta que termine.
    pub height: f32,
    /// Fase del parpadeo del cursor; solo se pinta si es `true`.
    pub cursor_visible: bool,
    /// Ancho de `query` con el tamaño del campo, medido por tu renderizador.
    pub query_width: f32,
    /// Muestra la presentación bajo la barra (qué es Spotlight y para qué sirve) con su botón
    /// «Continuar»; la app la quita al pulsarlo.
    pub intro: bool,
    /// El cursor está sobre «Continuar».
    pub intro_hovered: bool,
    /// Ancho de lo que devuelve `spotlight_completion`, medido igual.
    pub completion_width: f32,
}

/// Lo que hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotlightHit {
    /// La barra de escribir.
    Field,
    /// Un acceso redondo o una etiqueta.
    Category(SpotlightCategory),
    /// Una fila de resultados.
    Result(usize),
    /// El botón «Continuar» de la presentación.
    Continue,
}

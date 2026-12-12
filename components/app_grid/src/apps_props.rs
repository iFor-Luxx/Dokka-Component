use dokka_scene::{IconImage, Rect};

/// Cómo se reparten las apps en la ventana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppsView {
    /// Mosaico por categorías, con una fila de sugeridas arriba y un título por categoría (la vista
    /// de Tahoe por defecto).
    #[default]
    Categories,
    /// Mosaico de 7 columnas de la A a la Z, con el nombre bajo cada icono.
    Grid,
    /// Una fila por app, con el icono a la izquierda.
    List,
}

/// Una app de la ventana Apps.
#[derive(Debug, Clone, PartialEq)]
pub struct AppsItem {
    pub name: String,
    /// Imagen ya resuelta; sin ella se ve un cuadro del color del resaltado.
    pub image: Option<IconImage>,
    /// Posición de su categoría en [`AppsProps::categories`].
    pub category: usize,
    /// Si sale en la fila de sugeridas de la vista por categorías (caben 7).
    pub suggested: bool,
}

/// Lo que necesita la ventana Apps. Las apps llegan ya ordenadas (de la A a la Z): la ventana
/// solo filtra por categoría y búsqueda, y las reparte.
#[derive(Debug, Clone, Copy)]
pub struct AppsProps<'a> {
    /// Todas las apps, en el orden en que se muestran.
    pub apps: &'a [AppsItem],
    /// Nombres de las categorías, en el orden de las píldoras.
    pub categories: &'a [&'a str],
    /// La categoría elegida: sus píldoras se esconden y queda como ficha en el campo.
    pub category: Option<usize>,
    /// Lo escrito en el campo de búsqueda.
    pub query: &'a str,
    /// Si el cursor de texto está visible en este instante (parpadeo).
    pub caret_visible: bool,
    pub view: AppsView,
    /// Tema oscuro: tinte, texto y líneas cambian (el cristal sigue enseñando lo de detrás).
    pub dark: bool,
    /// Si la ventana dibuja el glifo ⋯. La app lo apaga cuando pone en `apps_more_bounds` el botón
    /// del Dropdown Menu compacto, que es el que abre Cuadrícula y Lista.
    pub draw_more: bool,
    /// La app bajo el cursor, como posición en las visibles (ver [`crate::apps_visible`]).
    pub highlighted: Option<usize>,
    /// La píldora bajo el cursor.
    pub hovered_chip: Option<usize>,
    /// Cuánto se ha desplazado el contenido, en píxeles de la ventana.
    pub scroll: f32,
    /// Dónde va la ventana.
    pub bounds: Rect,
}

/// Qué hay bajo el cursor en la ventana Apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppsHit {
    /// Una app, como posición en las visibles.
    App(usize),
    /// Una píldora de categoría.
    Chip(usize),
    /// La ficha de la categoría elegida (pulsarla la quita).
    Token,
    /// El botón ⋯ de la cabecera.
    More,
    /// El campo de búsqueda.
    Search,
}

use dokka_scene::IconImage;

/// Una cosa de la fila derecha.
#[derive(Debug, Clone)]
pub enum MenubarEntry {
    /// Un icono de estado.
    Icon(Option<IconImage>),
    /// La batería, con su porcentaje si quieres mostrarlo.
    Battery {
        /// Dibujo de la batería.
        image: Option<IconImage>,
        /// Carga de 0 a 100; `None` deja solo el icono.
        percent: Option<u8>,
    },
    /// El código del idioma, como "ES".
    Language(String),
}

/// Qué hay en un punto de la barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenubarHit {
    /// El logo del menú.
    Menu,
    /// Un elemento de la fila, por su número.
    Entry(usize),
    /// El aviso de actualización.
    Update,
    /// La hora.
    Clock,
}

/// Lo que necesita la barra.
#[derive(Debug, Clone, Default)]
pub struct MenubarProps<'a> {
    /// Logo del menú.
    pub mark: Option<IconImage>,
    /// Nombre de la app activa.
    pub app_name: &'a str,
    /// Fila derecha, de izquierda a derecha.
    pub entries: &'a [MenubarEntry],
    /// Icono del aviso de actualización; `None` si no hay nada que avisar.
    pub update: Option<IconImage>,
    /// Hora ya formateada.
    pub clock: &'a str,
    /// Lo que está bajo el cursor o tiene su panel abierto.
    pub active: Option<MenubarHit>,
}

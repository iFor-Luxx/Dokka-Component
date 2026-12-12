use crate::{
    ClippedPieces, Divider, Dot, DropdownDropMenu, GlassPanel, HeaderVeil, Icon, Label,
    LiftedPiece, Overlay, Panel, Shadow, Text, TextCursor, Thumbnail,
};

/// Todo lo que muestra una superficie.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub panel: Panel,
    /// Sombra suave bajo el fondo, con su forma redondeada. Solo Preferencias
    /// la pide; el resto vale `None` y se ve igual que hoy.
    pub panel_shadow: Option<Shadow>,
    /// Paneles extra sobre el fondo y bajo el resaltado, como la casilla de búsqueda.
    pub panels: Vec<Panel>,
    /// Paneles de cristal, sobre los `panels` y bajo los planos: el motor trata lo que hay
    /// detrás con su `Glass`. Es la única forma de pedir cristal.
    pub glass: Vec<GlassPanel>,
    /// Paneles planos (tinte y borde, sin cristal) sobre el cristal de la misma
    /// ventana, como el buscador, la selección y el hover de Preferencias: el
    /// cristal muestrearía el fondo de pantalla e ignoraría lo que hay debajo
    /// dentro de la ventana. El dock, el Launchpad y los paneles no los usan.
    pub flat_panels: Vec<Panel>,
    /// Piezas levantadas sobre todo el contenido: cristal con su sombra, que desenfoca lo que
    /// tiene debajo dentro de la ventana. Van y vienen por fotogramas sin reconstruir el resto.
    pub lifted: Vec<LiftedPiece>,
    /// Lista recortada sobre el `overlay`, como la que se despliega dentro de un panel.
    pub clipped: Option<ClippedPieces>,
    pub icons: Vec<Icon>,
    pub dots: Vec<Dot>,
    pub dividers: Vec<Divider>,
    /// Cursores tras un texto: la plataforma mide ese texto y los coloca.
    pub cursors: Vec<TextCursor>,
    pub thumbnails: Vec<Thumbnail>,
    pub labels: Vec<Label>,
    /// Textos sueltos, como los nombres bajo los iconos del Launchpad.
    pub texts: Vec<Text>,
    /// Resaltado suave detrás del elemento bajo el cursor.
    pub highlight: Option<Panel>,
    pub overlay: Option<Overlay>,
    /// Segundo panel del menú (submenú), sobre el principal y sin punta.
    pub submenu: Option<Overlay>,
    /// Gota del menú compacto a medio camino, sobre el `overlay` y la lista recortada.
    pub menu_drop: Option<DropdownDropMenu>,
    /// Cuánto se ve toda la escena, de 0 (oculta) a 1 (reposo). El dock siempre vale 1.
    pub opacity: f32,
    /// Escala del contenido sobre el fondo, con origen en el centro del fondo.
    /// El fondo solo se desvanece; el dock siempre vale 1.
    pub scale: f32,
    /// Desenfoque gaussiano del contenido en unidades lógicas, de 0 (nítido)
    /// al máximo del tema. Solo el Launchpad lo usa durante el zoom; el resto
    /// vale 0. No reconstruye capas: la plataforma lo aplica sobre la escena.
    pub blur: f32,
    /// Franja difuminada bajo la cabecera, solo Preferencias. La plataforma
    /// la dibuja entre el contenido y sus piezas (píldora y título); el resto
    /// vale `None` y se ve igual que hoy.
    pub header_veil: Option<HeaderVeil>,
}

impl Scene {
    /// Escena visible y sin nada más que su fondo: la app añade lo que dibuje.
    pub fn new(panel: Panel) -> Self {
        Self {
            panel,
            panel_shadow: None,
            panels: Vec::new(),
            glass: Vec::new(),
            flat_panels: Vec::new(),
            lifted: Vec::new(),
            clipped: None,
            icons: Vec::new(),
            dots: Vec::new(),
            dividers: Vec::new(),
            cursors: Vec::new(),
            thumbnails: Vec::new(),
            labels: Vec::new(),
            texts: Vec::new(),
            highlight: None,
            overlay: None,
            submenu: None,
            menu_drop: None,
            opacity: 1.0,
            scale: 1.0,
            blur: 0.0,
            header_veil: None,
        }
    }
}

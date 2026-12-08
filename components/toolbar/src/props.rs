//! Lo que lleva la barra.

use dokka_dropdown_menu::IconBuilder;
use dokka_scene::Rect;

/// De qué lado va un grupo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToolbarSide {
    /// Con la navegación, antes del título.
    Leading,
    /// Con las acciones, junto a la lupa.
    #[default]
    Trailing,
}

/// Un botón de la barra.
#[derive(Debug, Clone)]
pub struct ToolbarButton {
    /// Nombre: se lee en voz alta y es su texto en el menú ».
    pub label: String,
    /// Dibujo.
    pub icon: IconBuilder,
    /// Marcado, como la vista elegida.
    pub selected: bool,
    /// No se puede usar ahora.
    pub disabled: bool,
    /// Abre un menú: lleva una flecha pequeña.
    pub menu: bool,
    /// La acción principal, en color. Una como mucho.
    pub prominent: bool,
}

impl ToolbarButton {
    /// Un botón normal.
    pub fn new(label: impl Into<String>, icon: IconBuilder) -> Self {
        Self {
            label: label.into(),
            icon,
            selected: false,
            disabled: false,
            menu: false,
            prominent: false,
        }
    }

    /// Marcado o no.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Desactivado o no.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Con flecha de menú.
    pub fn menu(mut self) -> Self {
        self.menu = true;
        self
    }

    /// En color.
    pub fn prominent(mut self) -> Self {
        self.prominent = true;
        self
    }
}

/// Botones relacionados, sobre un mismo cristal. Apple recomienda tres grupos
/// como mucho.
#[derive(Debug, Clone)]
pub struct ToolbarGroup {
    /// Lado.
    pub side: ToolbarSide,
    /// Botones, de izquierda a derecha.
    pub buttons: Vec<ToolbarButton>,
}

/// El buscador del final.
#[derive(Debug, Clone, Copy, Default)]
pub struct ToolbarSearch<'a> {
    /// De 0 (solo la lupa) a 1 (desplegado).
    pub open: f32,
    /// Lo escrito.
    pub query: &'a str,
    /// Ancho de lo escrito, medido por quien pinta, para el cursor.
    pub query_width: f32,
    /// Fase visible del cursor.
    pub cursor: bool,
}

/// Qué hay en un punto de la barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarHit {
    /// Un botón: su grupo y su puesto en él.
    Button {
        /// Número de grupo.
        group: usize,
        /// Puesto dentro del grupo.
        index: usize,
    },
    /// El botón » con lo que no cabe.
    Overflow,
    /// La lupa o el buscador.
    Search,
    /// La ✕ del buscador.
    Clear,
}

/// Lo que necesita la barra.
#[derive(Debug, Clone)]
pub struct ToolbarProps<'a> {
    /// La franja que ocupa, de alto [`crate::TOOLBAR_HEIGHT`].
    pub bounds: Rect,
    /// Título de la ventana; vacío para no ponerlo.
    pub title: &'a str,
    /// Línea pequeña bajo el título; vacía para no ponerla.
    pub subtitle: &'a str,
    /// Grupos de botones.
    pub groups: &'a [ToolbarGroup],
    /// El buscador, si la ventana lo tiene.
    pub search: Option<ToolbarSearch<'a>>,
    /// Lo que está bajo el cursor.
    pub hovered: Option<ToolbarHit>,
    /// Botón que se ha convertido en menú: no se dibuja su icono.
    pub opened: Option<ToolbarHit>,
}

use std::sync::Arc;

use dokka_scene::Drawing;

/// Una fila.
#[derive(Debug, Clone, Default)]
pub struct SidebarItem {
    /// Lo que la identifica al elegirla; que no se repita.
    pub id: usize,
    pub label: String,
    pub icon: Option<Arc<Drawing>>,
    /// El icono cuando la fila está elegida (en blanco, normalmente).
    pub selected_icon: Option<Arc<Drawing>>,
    /// Cuadrado de color detrás del icono, como en Ajustes.
    pub badge: Option<Arc<Drawing>>,
    /// Texto a la derecha, normalmente cuántos hay; vacío si no lleva.
    pub count: String,
    /// Segundo nivel. Más hondo no conviene en una barra lateral.
    pub children: Vec<SidebarItem>,
    /// Se ven sus hijas.
    pub open: bool,
}

/// Un grupo de filas.
#[derive(Debug, Clone, Default)]
pub struct SidebarSection {
    /// Vacío si el grupo no lleva título.
    pub title: String,
    /// Plegada: solo se ve el título.
    pub closed: bool,
    pub items: Vec<SidebarItem>,
}

/// Tamaño de las filas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SidebarSize {
    /// Como Finder o Notas.
    #[default]
    Compact,
    /// Como la ventana de Ajustes, con cuadrados de color.
    Large,
}

/// Cómo se apoya en la ventana.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SidebarPlace {
    /// Panel de cristal separado de los bordes (macOS Tahoe).
    #[default]
    Floating,
    /// Hasta el borde de la ventana (macOS Golden Gate).
    Edge,
}

/// Qué hay en la barra y cómo está.
#[derive(Debug, Clone, Copy, Default)]
pub struct SidebarProps<'a> {
    pub sections: &'a [SidebarSection],
    /// `id` de la fila elegida.
    pub selected: Option<usize>,
    pub hovered: Option<SidebarHit>,
    pub size: SidebarSize,
    pub place: SidebarPlace,
    /// Dónde empiezan las filas, desde el borde superior de la ventana: deja
    /// sitio a los botones de ventana y al buscador.
    pub top: f32,
    /// Cuánto se ha desplazado la lista.
    pub scroll: f32,
    /// Texto cuando no hay filas.
    pub empty: &'a str,
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarHit {
    /// Una fila, por su `id`.
    Item(usize),
    /// La flecha que abre o cierra las hijas de la fila.
    Disclosure(usize),
    /// El título de una sección, por su posición.
    Section(usize),
}

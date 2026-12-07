use dokka_model::DockPosition;
use dokka_scene::{IconImage, Rect};

/// Una cosa que ocupa un lugar en el dock.
#[derive(Debug, Clone, Default)]
pub struct DockItem {
    /// Imagen del icono; sin ella se ve un cuadro neutro.
    pub image: Option<IconImage>,
    /// Nombre que muestra la etiqueta.
    pub label: String,
    /// Está abierta: lleva punto.
    pub running: bool,
    /// Ventana minimizada: se dibuja su miniatura y el icono como insignia.
    pub minimized: Option<u64>,
    /// Cuánto se levanta del dock, para el salto al abrir. 0 en reposo.
    pub lift: f32,
}

/// Lo que necesita el dock.
#[derive(Debug, Clone)]
pub struct DockProps<'a> {
    /// Iconos en orden.
    pub items: &'a [DockItem],
    /// Posición de la línea separadora: cuántos iconos van antes. `None` sin ella.
    pub separator_after: Option<usize>,
    /// Borde de la pantalla.
    pub position: DockPosition,
    /// Tamaño: 1 es el de siempre.
    pub scale: f32,
    /// Cuánto crece el icono bajo el cursor: de 0 (sin lupa) a 1 (completa).
    pub magnification: f32,
    /// Cursor, si está sobre el dock.
    pub cursor: Option<(f32, f32)>,
}

/// Dónde queda cada cosa.
#[derive(Debug, Clone, PartialEq)]
pub struct DockLayout {
    /// El fondo del dock.
    pub bar: Rect,
    /// El hueco de cada icono, en el mismo orden.
    pub slots: Vec<Rect>,
    /// La línea separadora.
    pub separator: Option<Rect>,
}

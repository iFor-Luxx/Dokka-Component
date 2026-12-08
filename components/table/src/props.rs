use std::sync::Arc;

use dokka_scene::Drawing;

/// Lo que va a la derecha de una fila de lista.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Accessory {
    #[default]
    None,
    /// Flecha: la fila lleva a otro nivel.
    Chevron,
    /// Un valor y la flecha.
    Value(String),
    /// Marca de elegida.
    Check,
}

/// Una fila de [`crate::grouped_list`].
#[derive(Debug, Clone, Default)]
pub struct ListRow {
    /// Lo que la identifica; que no se repita en toda la lista.
    pub id: usize,
    pub label: String,
    pub icon: Option<Arc<Drawing>>,
    pub accessory: Accessory,
}

/// Una tarjeta de la lista.
#[derive(Debug, Clone, Default)]
pub struct ListSection {
    /// Vacíos si no llevan.
    pub header: String,
    pub footer: String,
    pub rows: Vec<ListRow>,
}

/// Una columna. La última ocupa el ancho que quede.
#[derive(Debug, Clone, Default)]
pub struct TableColumn {
    pub title: String,
    pub width: f32,
    /// Alineada a la derecha, como los tamaños.
    pub end: bool,
}

/// El contenido de una casilla.
#[derive(Debug, Clone, Default)]
pub struct TableCell {
    pub text: String,
    /// Con qué se ordena si no es por el texto (fechas, tamaños).
    pub order: Option<i64>,
}

/// Una fila de [`crate::table`].
#[derive(Debug, Clone, Default)]
pub struct TableRow {
    /// Lo que la identifica; que no se repita.
    pub id: usize,
    pub cells: Vec<TableCell>,
    /// Va delante de la primera casilla.
    pub icon: Option<Arc<Drawing>>,
    /// El icono cuando la fila está elegida.
    pub selected_icon: Option<Arc<Drawing>>,
    pub children: Vec<TableRow>,
    /// Se ven sus hijas.
    pub open: bool,
}

/// Cómo está la tabla.
#[derive(Debug, Clone, Copy, Default)]
pub struct TableProps<'a> {
    pub columns: &'a [TableColumn],
    pub rows: &'a [TableRow],
    /// Los `id` elegidos.
    pub selected: &'a [usize],
    /// Columna que ordena y si va de menor a mayor.
    pub sort: Option<(usize, bool)>,
    /// Cuánto se han desplazado las filas.
    pub scroll: f32,
}

/// Qué hay bajo un punto de la tabla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableHit {
    /// Una fila, por su `id`.
    Row(usize),
    /// El triángulo que abre o cierra la fila.
    Disclosure(usize),
    /// El encabezado de una columna.
    Header(usize),
    /// La línea a la derecha de una columna: arrastrar la ensancha.
    Divider(usize),
}

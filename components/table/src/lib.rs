//! Lista y tabla al estilo macOS.
//!
//! - [`grouped_list`]: tarjetas redondeadas con encabezado y pie, como en
//!   Ajustes. A la derecha de cada fila, una flecha, un valor o una marca.
//! - [`table`]: columnas que se ordenan y se ensanchan, con filas alternas.
//!   Si las filas tienen hijas se ve como un árbol, con triángulos.
//!
//! No guardan estado: tu aplicación les dice qué está elegido, ordenado,
//! abierto y desplazado. [`table_select`], [`table_step`], [`table_sort`] y
//! [`table_resize`] hacen las cuentas habituales.

mod columns;
mod draw;
mod grouped;
mod props;
mod select;

pub use columns::{TableParts, table, table_hit, table_resize};
pub use grouped::{GroupedParts, grouped_list};
pub use props::{
    Accessory, ListRow, ListSection, TableCell, TableColumn, TableHit, TableProps, TableRow,
};
pub use select::{table_select, table_sort, table_step};

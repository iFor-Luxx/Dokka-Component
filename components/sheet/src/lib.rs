//! Hoja al estilo macOS (el "sheet"): una tarjeta de cristal que flota sobre su
//! ventana, atenuada hasta que se cierra, para una tarea corta. Lleva título,
//! texto, un contenido a tu gusto y los botones abajo a la derecha.
//!
//! [`sheet`] la dibuja, [`sheet_hit`] dice qué se pulsa, [`sheet_key`] qué
//! botón pulsa una tecla y [`SheetMotion`] la hace bajar, irse y cambiar de
//! alto.
//!
//! Con [`SheetPlace::Bottom`] sube desde abajo como en iPhone y iPad, y
//! [`SheetDrawer`] la deja jalar de su barrita.

mod drawer;
mod glass;
mod motion;
mod props;
mod view;
mod wrap;

pub use drawer::SheetDrawer;
pub use glass::sheet_glass;
pub use motion::SheetMotion;
pub use props::{
    Measure, SheetButton, SheetHit, SheetItem, SheetPlace, SheetProps, SheetRole, sheet_key,
};
pub use view::{SHEET_RADIUS, SHEET_WIDTH, SheetParts, sheet, sheet_choice, sheet_hit};

//! Una demo dentro de otra: la de fuera ya pintó el fondo.

use std::cell::Cell;

thread_local! {
    static EMBEDDED: Cell<bool> = const { Cell::new(false) };
}

/// Mientras esté activo, `paint_wallpaper` y `paint_backdrop` no pintan nada.
pub fn set_embedded(embedded: bool) {
    EMBEDDED.set(embedded);
}

pub(crate) fn is_embedded() -> bool {
    EMBEDDED.get()
}

//! Barra de progreso fina: pista gris y relleno azul según la fracción.
//!
//! No anima ni sabe qué avanza: recibe cuánto va, de 0 a 1.

mod view;

pub use view::{progress_bar, progress_bar_size};

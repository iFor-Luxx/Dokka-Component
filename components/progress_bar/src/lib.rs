//! Indicadores de progreso: barra fina, aro y el giratorio de macOS.
//!
//! La barra y el aro reciben cuánto va, de 0 a 1. Cuando no se sabe, sus
//! versiones `_busy` y el giratorio se mueven sin parar: reciben los segundos que
//! llevan y la app les pide cada fotograma.

mod circle;
mod icon;
mod spinner;
mod view;

pub use circle::{progress_circle, progress_circle_busy};
pub use spinner::progress_spinner;
pub use view::{progress_bar, progress_bar_busy, progress_bar_size};

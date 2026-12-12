//! El cristal de Dokka Components UI, definido **una sola vez**.
//!
//! Esta pieza no depende de nada: ni de la escena, ni del pintor, ni de ningún componente.
//! Se puede usar sola en otro proyecto. Aquí viven las cifras ópticas del cristal (`Glass`) y
//! sus ajustes ya medidos (`presets`). Todos los componentes eligen uno de los presets; para
//! cambiar el aspecto de todos a la vez se cambia aquí.
//!
//! El tinte, el borde y la sombra no están aquí: son del panel que lleva el cristal.

mod glass;
pub mod presets;

pub use glass::Glass;

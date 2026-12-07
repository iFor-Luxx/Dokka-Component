//! Motor líquido: da a cualquier pieza un movimiento elástico y aspecto de
//! cristal. Se enciende con el cursor, crece al mantenerla pulsada, se deja
//! arrastrar un poco como una goma y vuelve a su sitio rebotando.
//!
//! No dibuja ni lee el ratón: la app le avisa de lo que pasa, le pide un paso en
//! cada fotograma y coloca con él las formas de su componente.

mod liquid;
mod spring;

pub use liquid::Liquid;

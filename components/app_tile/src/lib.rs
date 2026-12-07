//! Baldosa uniforme de app: el icono sobre un cuadrado muy redondeado.
//!
//! Los iconos llegan con formas distintas. Si ya llenan un cuadrado, ocupan toda la baldosa;
//! si son una silueta (un círculo, un escudo) se centran sobre un degradado claro sacado de
//! sus propios colores. Así todas las apps se ven del mismo tamaño y forma.

mod app_tile;
mod tile_color;
mod tile_frame;
mod tile_paint;
mod tile_pixels;
mod tile_square;

pub use app_tile::app_tile;

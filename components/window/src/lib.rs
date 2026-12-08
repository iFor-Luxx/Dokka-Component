//! La ventana: el cuadro de esquinas redondeadas donde va todo lo demás, con
//! sus semáforos, su título, el filo y la sombra. Activa o inactiva.
//!
//! [`window`] la dibuja y [`window_hit`] dice qué hay bajo el cursor. No
//! guarda estado: tu aplicación la mueve, la agranda y le dice si está activa.
//! El contenido lo pones tú dentro de `WindowParts::content`, recortado al
//! radio de `WindowParts::frame`.

mod props;
mod view;

pub use props::{WindowCorner, WindowHit, WindowProps, WindowStyle};
pub use view::{WindowParts, window, window_hit, window_radius};

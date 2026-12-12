//! Barra lateral al estilo macOS: secciones con título que se pliegan, filas
//! con icono, nombre y contador, un segundo nivel y la elegida en azul. Flota
//! separada de los bordes (Tahoe) o llega hasta ellos (Golden Gate). Tu
//! contenido puede pasar por debajo o ir a su lado, sin taparse.
//!
//! [`sidebar`] la dibuja, [`sidebar_hit`] dice qué hay bajo el cursor y
//! [`sidebar_step`] mueve la elección con las flechas. No guarda estado: tu
//! aplicación le dice qué está abierto, elegido y desplazado.

mod glass;
mod keys;
mod props;
mod view;

pub use glass::{WINDOW_RADIUS, sidebar_glass};
pub use keys::sidebar_step;
pub use props::{SidebarHit, SidebarItem, SidebarPlace, SidebarProps, SidebarSection, SidebarSize};
pub use view::{SidebarParts, sidebar, sidebar_hit, sidebar_panel, sidebar_search_bounds};

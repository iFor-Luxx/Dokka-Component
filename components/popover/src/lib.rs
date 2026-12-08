//! Paneles flotantes: su fondo y su colocación sobre un punto, y el popover de
//! macOS, una ventana con punta que señala lo que la abrió sin taparlo. Si se
//! arrastra se despega (`popover_detached`): pierde la punta y gana una
//! cabecera con su botón de cerrar.
//!
//! El contenido lo pone quien lo usa, en tarjetas (`popover_card`).

mod outline;
mod popover;
mod view;

pub use outline::popover_outline;
pub use popover::{
    POPOVER_CARD_GAP, POPOVER_HEADER, POPOVER_INSET, POPOVER_RADIUS, POPOVER_WIDTH, Popover,
    popover_beside, popover_card, popover_close, popover_detached,
};
pub use view::{place_above, place_after, place_before, popover_panel, text};

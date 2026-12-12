//! Tres ayudas flotantes como las de Apple: la etiqueta con punta que nombra un
//! icono del Dock (`tooltip`), la ayuda del Mac que explica un control al dejar
//! el ratón quieto (`help_tag`, `HelpDelay`) y el consejo, una tarjeta con
//! título, texto y ✕ que señala una función (`tip_above`, `tip_below`).

mod help;
mod help_glass;
mod tip;
mod view;

pub use help::{HELP_DELAY, HelpDelay, HelpTag, help_tag};
pub use help_glass::help_tag_glass;
pub use tip::{
    TIP_DELAY, TIP_RADIUS, Tip, tip_above, tip_below, tip_close, tip_outline, tip_texts,
};
pub use view::{tooltip, tooltip_side};

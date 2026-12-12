//! Spotlight, el buscador del sistema, en tres momentos: la barra sola; la barra con sus
//! accesos redondos (apps, archivos, personas y acciones) cuando aún no se ha
//! escrito; la presentación (qué es y para qué sirve, con «Continuar»); y los resultados, con etiquetas para filtrar y la propuesta de
//! autocompletar.
//!
//! No guarda estado ni mide texto: la app le pasa qué hay escrito, los
//! resultados, cuánto se han abierto los accesos y el ancho de lo escrito.

mod filter;
mod icons;
mod intro;
mod layout;
mod props;
mod results;
mod view;

pub use filter::filter_spotlight_order;
pub use icons::SpotlightIcons;
pub use props::{SpotlightCategory, SpotlightHit, SpotlightItem, SpotlightProps};
pub use results::{filter_spotlight_items, spotlight_completion};
pub use view::{spotlight_hit, spotlight_necks, spotlight_panel, spotlight_size};

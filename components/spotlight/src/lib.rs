//! Buscador tipo Spotlight, en tres momentos: la barra sola; la barra con sus
//! accesos redondos (apps, archivos, personas y acciones) cuando aún no se ha
//! escrito; y los resultados, con etiquetas para filtrar y la propuesta de
//! autocompletar.
//!
//! No guarda estado ni mide texto: la app le pasa qué hay escrito, los
//! resultados, cuánto se han abierto los accesos y el ancho de lo escrito.

mod filter;
mod icons;
mod layout;
mod props;
mod results;
mod view;

pub use filter::filter_search_order;
pub use icons::SearchPanelIcons;
pub use props::{SearchCategory, SearchHit, SearchPanelItem, SearchPanelProps};
pub use results::{filter_search_items, search_panel_completion};
pub use view::{search_panel_hit, search_panel_necks, search_panel_panel, search_panel_size};

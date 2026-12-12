//! Cuadrícula de apps: el Launchpad a pantalla completa y la ventana Apps de macOS Tahoe.
//!
//! La ventana Apps ([`apps_window`]) es de cristal, con título y búsqueda, píldoras de categoría y
//! las apps en cuadrícula o lista. No guarda estado: la app le da las apps (ya ordenadas), la
//! categoría, la búsqueda y el desplazamiento, y con [`apps_hit`] sabe qué hay bajo el cursor.

mod apps_layout;
mod apps_props;
mod apps_view;
mod props;
mod view;

pub use apps_layout::{Measure, apps_hit, apps_max_scroll, apps_more_bounds, apps_visible};
pub use apps_props::{AppsHit, AppsItem, AppsProps, AppsView};
pub use apps_view::{AppsParts, apps_window};
pub use props::{AppGridItem, AppGridProps};
pub use view::{
    app_at, app_highlight, app_icons, app_texts, empty_label, grid_cells, page_capacity,
};

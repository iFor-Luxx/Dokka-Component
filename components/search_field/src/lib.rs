//! Casilla de búsqueda sin saber qué es el Launchpad.

mod clear;
mod cursor;
mod matches;
mod props;
mod settings;
mod suggestions;
mod view;

pub use clear::{SearchClear, search_clear, search_clear_at, search_clear_bounds};
pub use cursor::text_cursor;
pub use matches::search_matches;
pub use props::SearchFieldProps;
pub use settings::{settings_search_cursor, settings_search_text};
pub use suggestions::{
    SUGGESTION_HEIGHT, search_halo, suggestion_at, suggestion_highlight, suggestion_menu,
    suggestion_radius, suggestion_row,
};
pub use view::{
    search_bounds, search_contains, search_contains_at, search_cursor, search_label,
    search_label_at, search_magnifier, search_magnifier_at, search_panel, search_panel_at,
};

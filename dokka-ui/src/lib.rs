//! Dokka Components UI en una sola dependencia: la base, los componentes y, en
//! Windows, el pintor.
//!
//! ```toml
//! [dependencies]
//! dokka-ui = { git = "https://github.com/iFor-Luxx/Dokka-Component.git", tag = "v0.1.0" }
//! ```
//!
//! Cada componente es un módulo con su nombre (`dokka_ui::button`,
//! `dokka_ui::switch`…). La base está en `scene`, `theme`, `icons`, `model` y
//! `liquid`; el pintor y las ventanas, en `win`. Las pantallas completas
//! (`dock` y `menubar`) se activan con `features = ["screens"]`.

// Base
pub use dokka_glass as glass;
pub use dokka_icons as icons;
pub use dokka_liquid as liquid;
pub use dokka_model as model;
pub use dokka_scene as scene;
pub use dokka_theme as theme;

// Componentes
pub use dokka_alert as alert;
pub use dokka_app_grid as app_grid;
pub use dokka_app_tile as app_tile;
pub use dokka_background_panel as background_panel;
pub use dokka_battery_panel as battery_panel;
pub use dokka_button as button;
pub use dokka_calendar_panel as calendar_panel;
pub use dokka_checkbox as checkbox;
pub use dokka_color_well as color_well;
pub use dokka_combo_box as combo_box;
pub use dokka_control_center_panel as control_center_panel;
pub use dokka_control_gallery as control_gallery;
pub use dokka_date_picker as date_picker;
pub use dokka_date_stepper as date_stepper;
pub use dokka_disclosure as disclosure;
#[cfg(feature = "screens")]
pub use dokka_dock as dock;
pub use dokka_dropdown_list as dropdown_list;
pub use dokka_dropdown_menu as dropdown_menu;
pub use dokka_gradual_blur as gradual_blur;
pub use dokka_language_panel as language_panel;
pub use dokka_menu_panel as menu_panel;
#[cfg(feature = "screens")]
pub use dokka_menubar as menubar;
pub use dokka_music_panel as music_panel;
pub use dokka_nav_pill as nav_pill;
pub use dokka_network_panel as network_panel;
pub use dokka_notification as notification;
pub use dokka_page_dots as page_dots;
pub use dokka_page_header as page_header;
pub use dokka_popover as popover;
pub use dokka_preview_card as preview_card;
pub use dokka_progress_bar as progress_bar;
pub use dokka_search_field as search_field;
pub use dokka_segmented_control as segmented_control;
pub use dokka_settings_group as settings_group;
pub use dokka_settings_window as settings_window;
pub use dokka_setup_wizard as setup_wizard;
pub use dokka_sheet as sheet;
pub use dokka_sidebar as sidebar;
pub use dokka_slider as slider;
pub use dokka_spotlight as spotlight;
pub use dokka_stepper as stepper;
pub use dokka_storage_bar as storage_bar;
pub use dokka_switch as switch;
pub use dokka_table as table;
pub use dokka_tag as tag;
pub use dokka_text_field as text_field;
pub use dokka_toolbar as toolbar;
pub use dokka_tooltip as tooltip;
pub use dokka_update_card as update_card;
pub use dokka_update_window as update_window;
pub use dokka_volume_hud as volume_hud;
pub use dokka_volume_panel as volume_panel;
pub use dokka_wheel_picker as wheel_picker;
pub use dokka_widgets as widgets;
pub use dokka_window as window;
pub use dokka_window_controls as window_controls;

/// Pintar y abrir ventanas en Windows.
#[cfg(windows)]
pub mod win {
    pub use dokka_win_composition as composition;
    pub use dokka_win_surface as surface;
    pub use dokka_win_text as text;
}

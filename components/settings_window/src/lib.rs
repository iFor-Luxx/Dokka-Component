//! Ventana de ajustes completa: lista lateral con buscador y las páginas
//! General, Acerca de, Actualización, Almacenamiento, Fecha y hora, Idioma,
//! Dock y Barra superior.
//!
//! No guarda estado ni cambia nada en el equipo: recibe los valores, devuelve
//! la escena y dice qué control hay en cada punto.

mod builder;
mod computer_art;
mod computer_imac;
mod computer_macbook;
mod inline_editor;
mod navigation_list;
mod pages;
mod props;
mod reorder_list;
mod system_pages;
mod value_list;
mod view;
mod zone_list;

pub use dokka_date_stepper::DateEditor;
pub use dokka_nav_pill::Liquid;
pub use dokka_segmented_control::{SegmentedGlide, segmented_animate, segmented_position};
pub use dokka_slider::Swell;
pub use dokka_switch::{Lens, switch_animate};
pub use props::{SettingsControl, SettingsPage, SettingsValues, SettingsWindowProps, StorageItem};
pub use view::{SettingsWindow, settings_window, settings_window_size};

//! Almacenamiento: la barra por categorías y la tarjeta completa, con el disco,
//! el espacio usado y la leyenda.

mod card;
mod view;

pub use card::{StorageCard, StorageCardProps, StorageCategory, storage_card, storage_card_height};
pub use view::{StorageSegment, storage_bar, storage_bar_height, storage_color};

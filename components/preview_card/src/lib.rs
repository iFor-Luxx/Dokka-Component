//! Vistas en vivo de las ventanas de una app, con su título y controles de música.
//!
//! `stack_*` es la tarjeta agrupada: una ventana por página, difuminado abajo
//! y `StackMotion` para abrirla desde su icono. `preview_card` las pone en fila.

mod media_controls;
mod media_icons;
mod props;
mod stack;
mod stack_motion;
mod view;
mod window_buttons;

pub use media_controls::{MediaIcons, media_buttons};
pub use props::{NowPlaying, PreviewHover, PreviewWindow};
pub use stack::{
    BlurBand, STACK_RADIUS, stack_blur, stack_bounds, stack_button_icons, stack_buttons,
    stack_dot_at, stack_dots, stack_media, stack_media_icons, stack_media_pill, stack_size,
    stack_thumbnails, stack_title,
};
pub use stack_motion::StackMotion;
pub use view::{preview_card, preview_size, preview_slot};
pub use window_buttons::{WindowButtonIcons, window_button_areas};

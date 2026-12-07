//! Indicador de volumen: el cristal que sale al pulsar las teclas de volumen, en
//! dos estilos (Golden Gate y el cuadrado clásico).
//!
//! No guarda estado, no lee el teclado ni se esconde solo: tu aplicación le da
//! el nivel, decide cuándo mostrarlo y lo coloca con `volume_hud_bounds`.

mod classic;
mod golden_gate;
mod parts;
mod props;
mod view;

pub use props::{HudStyle, VOLUME_HUD_STEPS, VolumeHudProps};
pub use view::{volume_hud, volume_hud_bounds, volume_hud_size, volume_hud_step};

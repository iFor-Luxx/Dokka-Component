//! Indicador de volumen: el cristal que sale al pulsar las teclas de volumen, en
//! tres estilos: Golden Gate, el cuadrado clásico y el de iPhone.
//!
//! Golden Gate y el clásico salen de `volume_hud`. El de iPhone brota del borde
//! izquierdo y tiene su propia función, `volume_hud_edge`; para pintarlo:
//! rellena `outline` con `body`; recortando a ese contorno, pinta `track`;
//! recortando a `track`, rellena `fill` con `fill_color`; y encima pon `icon`.
//!
//! No guarda estado, no lee el teclado ni se esconde solo: tu aplicación le da
//! el nivel, decide cuándo mostrarlo y lo coloca con `volume_hud_bounds`.

mod classic;
mod edge;
mod edge_speaker;
mod golden_gate;
mod parts;
mod props;
mod view;

pub use edge::{
    EdgeHud, EdgeHudProps, volume_hud_edge, volume_hud_edge_hit, volume_hud_edge_level,
};
pub use props::{HudStyle, VOLUME_HUD_STEPS, VolumeHudProps};
pub use view::{volume_hud, volume_hud_bounds, volume_hud_size, volume_hud_step};

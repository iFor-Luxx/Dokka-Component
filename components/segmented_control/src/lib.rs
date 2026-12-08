//! Segmentado estilo Tahoe para elegir una opción entre varias.
//!
//! Tres aspectos (`SegmentedStyle`): gris con pastilla blanca (ajustes),
//! pestañas de cristal y selección rellena de color. Con `SegmentedGlide` la
//! pastilla se hincha en lente al pulsarla, se arrastra entre opciones y encaja
//! con calma (`segmented_liquid`, o `segmented_animate` sobre una escena ya
//! hecha). Para elegir varias a la vez, `segmented_toggles`.
//!
//! No sabe qué ajusta: recibe los textos y el índice elegido; si la isla usa
//! otro tipo, lo traduce.

mod layout;
mod motion;
mod props;
mod toggles;
mod view;

pub use layout::{segment_bounds, segmented_position, segmented_touch};
pub use motion::SegmentedGlide;
pub use props::{SegmentedProps, SegmentedStyle};
pub use toggles::{Toggles, segmented_toggles};
pub use view::{
    segmented_animate, segmented_at, segmented_liquid, segmented_liquid_texts, segmented_panels,
    segmented_texts,
};

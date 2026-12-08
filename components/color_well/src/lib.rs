//! Casilla de color y selector, como los de macOS.
//!
//! - [`color_well`]: la casilla pintada del color elegido.
//! - [`swatch_popover`]: el globo rápido de muestras con «Más colores…».
//! - [`color_picker`]: el contenido de la ventana Colores (rueda,
//!   deslizadores, lápices, opacidad y casillas guardadas). La ventana la pone
//!   tu aplicación.
//!
//! Todo se devuelve como una lista de [`Layer`] que se pinta en orden.

mod color;
mod layer;
mod picker;
mod swatches;
mod well;
mod wheel;

pub use color::ColorValue;
pub use layer::Layer;
pub use picker::{
    PICKER_HEIGHT, PICKER_WIDTH, PickerHit, PickerLayout, PickerProps, PickerTab, color_picker,
    pencil_color, picker_drag, picker_hit, picker_layout,
};
pub use swatches::{SwatchPopover, swatch_color, swatch_popover, swatch_step};
pub use well::{WELL_HEIGHT, WELL_WIDTH, WellState, color_well};
pub use wheel::color_wheel;

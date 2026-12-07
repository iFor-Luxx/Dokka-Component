//! Ruedas para elegir, como un tambor: se arrastran, se lanzan y caen justo en
//! una opción. Las que se acaban se estiran como goma y vuelven.
//!
//! No sabe qué elige: recibe las columnas con sus textos y un [`Wheel`] por
//! columna, que la aplicación guarda y hace avanzar.

mod view;
mod wheel;

pub use view::{
    WHEEL_HEIGHT, WHEEL_ROW, WheelColumn, WheelParts, wheel_column_at, wheel_columns, wheel_offset,
};
pub use wheel::Wheel;

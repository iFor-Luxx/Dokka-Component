//! Fecha y hora al estilo macOS: se leen de corrido, se toca el número que se
//! quiere cambiar y un solo par de flechas lo sube o lo baja. También con el
//! teclado: flechas y números. Las flechas son de Liquid Glass.

mod edit;
mod view;

pub use dokka_liquid::Liquid;
pub use edit::{DateEditor, date_stepper_step};
pub use view::{
    DateHit, DateStepper, DateStepperProps, date_stepper, date_stepper_arrows,
    date_stepper_control, date_stepper_field, date_stepper_hit,
};

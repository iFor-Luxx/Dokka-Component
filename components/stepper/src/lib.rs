//! El *stepper* de Apple: una cápsula pequeña que sube y baja un valor. No lo
//! muestra: va al lado de lo que sí (un campo o un texto). Es de cristal: al
//! pulsarlo se hincha, se enciende y se deja jalar (`Liquid`).
//!
//! [`stepper`] la dibuja, [`stepper_hit`] dice qué lado está bajo el cursor,
//! [`stepper_step`] hace la cuenta y [`StepperHold`] repite al mantenerlo.

mod hold;
mod view;

pub use dokka_liquid::Liquid;
pub use hold::StepperHold;
pub use view::{
    StepperParts, StepperProps, StepperSide, StepperStyle, stepper, stepper_hit, stepper_size,
    stepper_step,
};

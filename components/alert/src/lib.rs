//! Alerta al estilo macOS: icono, título y texto a la izquierda y botones en
//! cápsula, centrada sobre una ventana que se oscurece. Puede llevar triángulo
//! de precaución, una casilla y un campo de texto o de contraseña.
//!
//! [`alert`] la dibuja, [`alert_hit`] dice qué se pulsa, [`alert_key`] qué botón
//! pulsa una tecla y [`AlertMotion`] la hace aparecer, irse y sacudirse.

mod glass;
mod icons;
mod motion;
mod props;
mod view;
mod wrap;

pub use glass::alert_glass;
pub use motion::AlertMotion;
pub use props::{AlertButton, AlertHit, AlertProps, AlertRole, Measure, alert_key};
pub use view::{ALERT_RADIUS, ALERT_WIDTH, AlertParts, alert, alert_hit};

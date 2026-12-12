//! Notificación al estilo macOS: banner de cristal con icono, título y texto.
//! Al pasar el cursor salen la ✕ y las acciones, se puede responder ahí mismo,
//! se descarta jalándola hacia la derecha y las de una app se apilan.
//!
//! [`notification`] la dibuja, [`notification_stack`] coloca un grupo y
//! [`NotificationMotion`] la hace entrar, esperar e irse sin rebotar.

mod bloom;
mod glass;
mod motion;
mod props;
mod ripple;
mod stack;
mod view;
mod wrap;

pub use bloom::NotificationBloom;
pub use glass::notification_glass;
pub use motion::NotificationMotion;
pub use props::{Measure, NotificationHit, NotificationProps};
pub use ripple::{
    NOTIFICATION_RIPPLE_REACH, NotificationRipple, NotificationRippleFrame,
    NotificationRippleSample,
};
pub use stack::{
    NOTIFICATION_STACK_GAP, NotificationHeader, NotificationSlot, notification_header,
    notification_stack,
};
pub use view::{
    NOTIFICATION_RADIUS, NOTIFICATION_WIDTH, NotificationClose, NotificationParts, notification,
    notification_hit,
};

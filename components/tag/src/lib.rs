//! Tres etiquetas pequeñas como las de macOS: el aviso con su punto de color
//! (`notice`), la ficha de un campo de destinatarios (`token`, `TokenList`) y el
//! contador rojo sobre un icono (`badge`). Además, la píldora de categoría de Apps (`chip`).

mod badge;
mod chip;
mod notice;
mod token;

pub use badge::{Badge, badge};
pub use chip::{CHIP_GAP, CHIP_HEIGHT, Chip, chip, chip_width};
pub use notice::{NOTICE_HEIGHT, Notice, NoticeKind, notice, notice_width};
pub use token::{TOKEN_GAP, TOKEN_HEIGHT, Token, TokenList, token, token_width};

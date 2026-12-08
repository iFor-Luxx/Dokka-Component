//! Tres etiquetas pequeñas como las de macOS: el aviso con su punto de color
//! (`notice`), la ficha de un campo de destinatarios (`token`, `TokenList`) y el
//! contador rojo sobre un icono (`badge`).

mod badge;
mod notice;
mod token;

pub use badge::{Badge, badge};
pub use notice::{NOTICE_HEIGHT, Notice, NoticeKind, notice, notice_width};
pub use token::{TOKEN_GAP, TOKEN_HEIGHT, Token, TokenList, token, token_width};

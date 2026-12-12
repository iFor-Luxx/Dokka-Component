//! Puntos de página sin saber qué es el Launchpad. Sirven solos, dentro de
//! una cápsula como el control de páginas de Apple (`control_dots`,
//! `control_capsule`) o con el punto activo hecho gota líquida (`DotFlow`,
//! `drop_outlines`).

mod control;
mod flow;
mod glass;
mod props;
mod view;

pub use control::{control_capsule, control_dots, control_page, window_first};
pub use flow::{DotFlow, drop_outlines};
pub use glass::dots_glass;
pub use props::PageDotsProps;
pub use view::{dot_at, dot_halo, page_dots};

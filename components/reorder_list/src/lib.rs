//! Lista que se ordena arrastrando: cada fila con su tirador, nombre e interruptor.

mod view;

pub use dokka_switch::{Lens, switch_animate, switch_touch};
pub use view::{
    ReorderDrag, ReorderHit, ReorderParts, ReorderRow, reorder_list, reorder_list_height,
    reorder_list_hit, reorder_list_target,
};

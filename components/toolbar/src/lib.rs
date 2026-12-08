//! Barra de herramientas de una ventana, como las de macOS: no es una franja
//! con botones, son grupos sueltos de cristal sobre el contenido. Un botón solo
//! va en un círculo y varios relacionados, en una cápsula. A la izquierda van
//! la navegación y el título; a la derecha, las acciones y la lupa, que se
//! despliega en un buscador. Lo que no cabe se guarda tras un botón ».
//!
//! No guarda estado: tu aplicación dice qué botones hay, cuál está bajo el
//! cursor o marcado y qué hace cada uno. Para que un grupo se hinche y se deje
//! jalar, guarda un [`ToolbarPress`] por grupo y pásalo a [`toolbar_press`].
//! Para que al pulsar un botón se alce una lente que se desliza a sus vecinos
//! (y para la marca de un grupo como iconos o lista), guarda un
//! `SegmentedGlide` y pásalo a [`toolbar_slide`].

mod background;
mod blend;
mod icons;
mod layout;
mod menu;
mod press;
mod props;
mod view;

pub use background::{ToolbarBackdrop, ToolbarBackground, toolbar_backdrop};
pub use dokka_dropdown_menu::IconBuilder;
pub use dokka_segmented_control::SegmentedGlide;
pub use layout::{
    TOOLBAR_HEIGHT, ToolbarLayout, toolbar_button, toolbar_hit, toolbar_layout, toolbar_position,
};
pub use menu::{toolbar_overflow_item, toolbar_overflow_rows};
pub use press::ToolbarPress;
pub use props::{
    ToolbarButton, ToolbarGroup, ToolbarHit, ToolbarProps, ToolbarSearch, ToolbarSide,
};
pub use view::{ToolbarParts, ToolbarPiece, toolbar, toolbar_press, toolbar_slide};

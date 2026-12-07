//! Casilla con lista: la fila muestra el valor elegido y al abrirse despliega
//! las opciones debajo, hasta seis a la vez.

mod view;

pub use view::{
    DropdownHit, DropdownParts, DropdownProps, dropdown_list, dropdown_list_height,
    dropdown_list_hit, dropdown_list_visible,
};

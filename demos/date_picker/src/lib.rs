//! Demo del selector de fecha: elige arriba la forma. Con el teclado, las
//! flechas mueven el día (o giran las ruedas), Espacio abre y Escape cierra.

mod draw;
mod field;
mod state;

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let now = js_sys::Date::new_0();
    let today = (
        now.get_full_year() as u16,
        now.get_month() as u16 + 1,
        now.get_date() as u16,
    );
    dokka_web_canvas::run(state::PickerDemo::new(today))
}

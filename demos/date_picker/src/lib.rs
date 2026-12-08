//! Demo del selector de fecha: elige arriba la forma (o con `?estilo=` en la
//! dirección, para la portada). Con el teclado, las
//! flechas mueven el día (o giran las ruedas), Espacio abre y Escape cierra.

mod draw;
mod field;
mod state;

use wasm_bindgen::prelude::*;

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
    let now = js_sys::Date::new_0();
    let today = (
        now.get_full_year() as u16,
        now.get_month() as u16 + 1,
        now.get_date() as u16,
    );
    let mut demo = state::PickerDemo::new(today);
    let query = web_sys::window().and_then(|window| window.location().search().ok());
    if let Some(style) = query
        .as_deref()
        .and_then(|query| query.strip_prefix("?estilo="))
    {
        demo.choose(style);
    }
    Ok(demo)
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    dokka_web_canvas::run(demo()?)
}

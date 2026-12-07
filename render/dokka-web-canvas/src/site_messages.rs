use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::MessageEvent;

use crate::material::{Material, material, set_material};

/// Lee un número del mensaje, si está.
fn number(data: &JsValue, key: &str) -> Option<f64> {
    Reflect::get(data, &JsValue::from_str(key)).ok()?.as_f64()
}

/// `#rrggbb` → (r, g, b).
fn hex(text: &str) -> Option<(u8, u8, u8)> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(digits.get(range)?, 16).ok();
    Some((channel(0..2)?, channel(2..4)?, channel(4..6)?))
}

/// Interpreta el mensaje del sitio y cambia el material. Devuelve `true` si algo cambió.
///
/// Formato: `{ tipo: "material", desenfoque?: px, opacidad?: 0..2, color?: "#rrggbb" | null }`.
/// Solo se aceptan mensajes del mismo origen.
pub(crate) fn apply_site_message(event: &MessageEvent) -> bool {
    let own_origin = web_sys::window().and_then(|w| w.location().origin().ok());
    if own_origin.as_deref() != Some(event.origin().as_str()) {
        return false;
    }
    let data = event.data();
    let is_material = Reflect::get(&data, &JsValue::from_str("tipo"))
        .ok()
        .and_then(|v| v.as_string())
        .is_some_and(|v| v == "material");
    if !is_material {
        return false;
    }
    let before = material();
    let mut next: Material = before;
    if let Some(blur) = number(&data, "desenfoque") {
        next.blur = blur.clamp(0.0, 80.0);
    }
    if let Some(opacity) = number(&data, "opacidad") {
        next.tint_opacity = (opacity as f32).clamp(0.0, 2.0);
    }
    if let Ok(color) = Reflect::get(&data, &JsValue::from_str("color")) {
        if color.is_null() {
            next.tint_color = None;
        } else if let Some(rgb) = color.as_string().as_deref().and_then(hex) {
            next.tint_color = Some(rgb);
        }
    }
    set_material(next);
    next != before
}

/// Conecta el canal de mensajes con el sitio.
pub(crate) fn listen_to_site(mut on_change: impl FnMut() + 'static) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no hay ventana"))?;
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut(MessageEvent)>::new(
        move |event: MessageEvent| {
            if apply_site_message(&event) {
                on_change();
            }
        },
    );
    window.add_event_listener_with_callback("message", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

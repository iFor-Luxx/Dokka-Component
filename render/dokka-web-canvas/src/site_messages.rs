use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::MessageEvent;

/// Lee el `id` de un mensaje `{ tipo: "estilo", id }` del mismo origen.
pub(crate) fn variant_requested(event: &MessageEvent) -> Option<String> {
    let own_origin = web_sys::window().and_then(|w| w.location().origin().ok());
    if own_origin.as_deref() != Some(event.origin().as_str()) {
        return None;
    }
    let data = event.data();
    let text = |key: &str| {
        Reflect::get(&data, &JsValue::from_str(key))
            .ok()?
            .as_string()
    };
    if text("tipo")? != "estilo" {
        return None;
    }
    text("id")
}

/// Conecta el canal de mensajes con el sitio: `on_variant` recibe el estilo pedido.
pub(crate) fn listen_to_site(mut on_variant: impl FnMut(&str) + 'static) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no hay ventana"))?;
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut(MessageEvent)>::new(
        move |event: MessageEvent| {
            if let Some(id) = variant_requested(&event) {
                on_variant(&id);
            }
        },
    );
    window.add_event_listener_with_callback("message", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

use wasm_bindgen::prelude::*;
use web_sys::{MutationObserver, MutationObserverInit, Window};

/// Ventana que decide el tema: la página que contiene el iframe, o la propia si se abre sola.
fn host() -> Option<Window> {
    let window = web_sys::window()?;
    match window.parent() {
        Ok(Some(parent)) => Some(parent),
        _ => Some(window),
    }
}

/// `true` si el sitio está en modo oscuro (clase `dark` en `<html>` de la página
/// que contiene el iframe); abierta sola, sigue la preferencia del sistema.
pub(crate) fn site_is_dark() -> bool {
    let (Some(host), Some(own)) = (host(), web_sys::window()) else {
        return false;
    };
    if !same_window(&host) {
        let root = host.document().and_then(|d| d.document_element());
        if let Some(root) = root {
            return root.class_list().contains("dark");
        }
    }
    own.match_media("(prefers-color-scheme: dark)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

fn same_window(host: &Window) -> bool {
    web_sys::window().is_some_and(|w| JsValue::from(w) == JsValue::from(host.clone()))
}

/// Avisa con `on_change` cada vez que el sitio cambia de tema.
pub(crate) fn watch_site_theme(on_change: impl FnMut() + 'static) -> Result<(), JsValue> {
    let Some(root) = host()
        .and_then(|h| h.document())
        .and_then(|d| d.document_element())
    else {
        return Ok(());
    };
    let mut on_change = on_change;
    let callback = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |_, _| on_change());
    let observer = MutationObserver::new(callback.as_ref().unchecked_ref())?;
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    observer.observe_with_options(&root, &options)?;
    callback.forget();
    Ok(())
}

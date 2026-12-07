use wasm_bindgen::prelude::*;
use web_sys::FontFace;

/// Familia con la que se registra la fuente de iconos Lucide.
pub(crate) const ICON_FAMILY: &str = "DokkaLucide";

/// Registra la fuente Lucide (la misma que usan los iconos del proyecto, servida
/// desde `public/demos/lucide.ttf`) y avisa con `on_ready` al estar lista.
pub fn load_icon_font(on_ready: impl FnMut() + 'static) -> Result<(), JsValue> {
    // Un solo archivo compartido por todas las demos, junto a sus carpetas.
    let face = FontFace::new_with_str(ICON_FAMILY, "url(../lucide.ttf)")?;
    let document = web_sys::window()
        .and_then(|w| w.document())
        .ok_or_else(|| JsValue::from_str("sin documento"))?;
    document.fonts().add(&face)?;
    let ready = Closure::<dyn FnMut(JsValue)>::new({
        let mut on_ready = on_ready;
        move |_| on_ready()
    });
    let _ = face.load()?.then(&ready);
    ready.forget();
    Ok(())
}

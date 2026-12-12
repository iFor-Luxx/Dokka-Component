use dokka_scene::{Panel, Rect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::device_scale::device_scale;
use crate::lens::lens;
use crate::paint_panel::paint_panel;
use crate::rounded_rect::trace_rounded_rect;

/// Desenfoque del fondo bajo el cristal, en píxeles lógicos (aproxima el del sistema).
const BLUR: f64 = 24.0;
/// Desenfoque bajo la lente: poco, para que la curva del borde se vea.
const LENS_BLUR: f64 = 8.0;
/// Desenfoque de una gota, como en `drop_layer.rs` de Windows.
const DROP_BLUR: f64 = 2.5;

/// Cristal: el fondo ya pintado se desenfoca dentro de la forma del panel y
/// encima va el tinte con su borde, igual que `PanelLayer::add`.
pub fn paint_glass(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    blur_backdrop(ctx, panel)?;
    paint_panel(ctx, panel)
}

/// Solo el desenfoque del fondo, sin tinte (lo usan las tejas, que pintan el suyo).
pub(crate) fn blur_backdrop(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    ctx.save();
    let bent = lens(ctx, panel, LENS_BLUR).and_then(|()| {
        // Base de luminosidad del acrílico, igual para todos los paneles.
        trace_rounded_rect(ctx, panel.bounds, panel.corner_radius)?;
        ctx.set_fill_style_str("rgba(255, 255, 255, 0.5)");
        ctx.fill();
        Ok(())
    });
    ctx.restore();
    bent
}

/// Desenfoque suave y sin base blanca: se sigue viendo lo de detrás.
pub(crate) fn blur_drop(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    lens(ctx, panel, DROP_BLUR)
}

/// Como `blur_drop`, dentro del recorte que ya esté puesto y que abarca `area`.
pub(crate) fn blur_clipped_drop(ctx: &CanvasRenderingContext2d, area: Rect) -> Result<(), JsValue> {
    blur_area(ctx, area, DROP_BLUR, false)
}

/// Velo sobre un fondo oscuro: el fondo se desenfoca y lleva el tinte del panel, sin la
/// base blanca del acrílico (el texto claro del Launchpad se leería mal sobre ella).
pub fn paint_veil(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    blur_behind(ctx, panel, BLUR, false)?;
    paint_panel(ctx, panel)
}

fn blur_behind(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    blur: f64,
    luminosity_base: bool,
) -> Result<(), JsValue> {
    ctx.save();
    trace_rounded_rect(ctx, panel.bounds, panel.corner_radius)?;
    ctx.clip();
    let blurred = blur_area(ctx, panel.bounds, blur, luminosity_base);
    ctx.restore();
    blurred
}

/// Desenfoca lo ya pintado en `b`, dentro del recorte actual.
fn blur_area(
    ctx: &CanvasRenderingContext2d,
    b: Rect,
    blur: f64,
    luminosity_base: bool,
) -> Result<(), JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let scale = device_scale(ctx);
    if b.width <= 0.0 || b.height <= 0.0 {
        return Ok(());
    }
    // Origen del lienzo en píxeles de dispositivo, incluida la traslación actual.
    let (tx, ty) = ctx.get_transform().map_or((0.0, 0.0), |m| (m.e(), m.f()));
    let (sx, sy) = (tx + f64::from(b.x) * scale, ty + f64::from(b.y) * scale);
    let (sw, sh) = (f64::from(b.width) * scale, f64::from(b.height) * scale);

    ctx.save();
    ctx.set_filter(&format!("blur({}px)", blur * scale));
    // Se dibuja sin la transformación: el origen y el destino van en píxeles de dispositivo.
    ctx.reset_transform()?;
    ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &canvas, sx, sy, sw, sh, sx, sy, sw, sh,
    )?;
    // Base de luminosidad del acrílico: aclara el fondo bajo el cristal, igual para todos
    // los paneles (los tintes del tema están pensados para un escritorio claro).
    ctx.reset_transform()?;
    ctx.set_filter("none");
    if luminosity_base {
        ctx.set_fill_style_str("rgba(255, 255, 255, 0.6)");
        ctx.fill_rect(sx, sy, sw, sh);
    }
    ctx.restore();
    Ok(())
}

/// Tarjeta de ajustes sobre cristal: en Windows va dentro de la ventana de
/// Preferencias (`settings.sidebar`); suelta, con su tinte casi transparente,
/// se vería distinta al resto de paneles. Se le da el mismo cristal.
pub fn glass_card(theme: &dokka_theme::Theme, panel: Panel) -> Panel {
    Panel {
        tint: theme.settings.sidebar,
        border: theme.settings.sidebar_border,
        ..panel
    }
}

//! El Liquid Glass del Centro de control. Las piezas sueltas y las fundidas
//! usan este mismo material, que no depende de su tamaño ni de su forma: así
//! no cambian de color al juntarse.

use dokka_scene::{Panel, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::css_color;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, HtmlCanvasElement};

/// Desenfoque de lo que se ve a través y del reflejo curvado del borde.
const BLUR: f64 = 12.0;
const RIM_BLUR: f64 = 3.0;
/// Cuánto se amplía lo que refleja el borde.
const BEND: f64 = 1.07;
/// Ancho de la franja que curva la luz.
const BAND: f64 = 16.0;
/// Margen que se copia alrededor del panel.
const MARGIN: f64 = 48.0;
/// Para dibujar solo la sombra, la forma se pinta así de lejos.
const FAR: f64 = 20_000.0;

/// Una pieza suelta o varias fundidas en una.
pub(crate) enum Shape<'a> {
    Piece(&'a Panel),
    Fluid(&'a [Vec<(f32, f32)>]),
}

/// La luz de una pieza pulsada: centro, radio e intensidad de 0 a 1.
pub(crate) struct Light {
    pub center: (f64, f64),
    pub radius: f64,
    pub strength: f64,
}

/// El tema claro tal cual, o con la letra blanca para el cristal oscuro.
pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        let white = |alpha| dokka_scene::Color::rgba(255, 255, 255, alpha);
        theme.menubar.text = white(255);
        theme.tray.text = white(255);
        theme.tray.secondary = white(190);
        theme.tray.circle = white(36);
        theme.tray.circle_icon = white(245);
        theme.tray.track = white(60);
        theme.settings.slider_track = white(60);
    }
    theme
}

/// Lo que hay detrás del panel, copiado antes de pintar las piezas.
pub(crate) struct Glass {
    frost: HtmlCanvasElement,
    rim: HtmlCanvasElement,
}

fn canvas() -> Result<HtmlCanvasElement, JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("no hay documento"))?;
    Ok(document.create_element("canvas")?.unchecked_into())
}

fn context(canvas: &HtmlCanvasElement) -> Result<CanvasRenderingContext2d, JsValue> {
    Ok(canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("sin contexto 2d"))?
        .unchecked_into())
}

impl Glass {
    pub(crate) fn new() -> Result<Self, JsValue> {
        Ok(Self {
            frost: canvas()?,
            rim: canvas()?,
        })
    }

    /// Copia lo ya pintado bajo `panel`, desenfocado y avivado.
    pub(crate) fn capture(
        &self,
        ctx: &CanvasRenderingContext2d,
        panel: dokka_scene::Rect,
    ) -> Result<(), JsValue> {
        let Some(source) = ctx.canvas() else {
            return Ok(());
        };
        let source: HtmlCanvasElement = source.unchecked_into();
        let now = ctx.get_transform()?;
        let scale = now.a();
        let x = now.e() + (f64::from(panel.x) - MARGIN) * scale;
        let y = now.f() + (f64::from(panel.y) - MARGIN) * scale;
        let width = (f64::from(panel.width) + MARGIN * 2.0) * scale;
        let height = (f64::from(panel.height) + MARGIN * 2.0) * scale;
        for (target, blur, grow) in [(&self.frost, BLUR, 1.0), (&self.rim, RIM_BLUR, BEND)] {
            if target.width() != source.width() || target.height() != source.height() {
                target.set_width(source.width());
                target.set_height(source.height());
            }
            let copy = context(target)?;
            copy.clear_rect(
                0.0,
                0.0,
                f64::from(target.width()),
                f64::from(target.height()),
            );
            copy.set_filter(&format!("blur({}px) saturate(1.6)", blur * scale));
            let (wide, tall) = (width * grow, height * grow);
            copy.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                &source,
                x,
                y,
                width,
                height,
                x - (wide - width) / 2.0,
                y - (tall - height) / 2.0,
                wide,
                tall,
            )?;
        }
        Ok(())
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        shape: &Shape,
        shadow: Option<&Shadow>,
        lights: &[Light],
        dark: bool,
    ) -> Result<(), JsValue> {
        let scale = ctx.get_transform()?.a();
        if let Some(shadow) = shadow {
            ctx.save();
            ctx.begin_path();
            ctx.rect(-10_000.0, -10_000.0, 20_000.0, 20_000.0);
            trace(ctx, shape)?;
            ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
            ctx.set_shadow_color(&css_color(shadow.color));
            ctx.set_shadow_blur(f64::from(shadow.blur) * scale);
            ctx.set_shadow_offset_x((FAR + f64::from(shadow.offset.0)) * scale);
            ctx.set_shadow_offset_y(f64::from(shadow.offset.1) * scale);
            ctx.translate(-FAR, 0.0)?;
            ctx.begin_path();
            trace(ctx, shape)?;
            ctx.set_fill_style_str("#000");
            ctx.fill();
            ctx.restore();
        }
        ctx.save();
        let painted = self.body(ctx, shape, lights, dark);
        ctx.restore();
        painted
    }

    fn body(
        &self,
        ctx: &CanvasRenderingContext2d,
        shape: &Shape,
        lights: &[Light],
        dark: bool,
    ) -> Result<(), JsValue> {
        ctx.begin_path();
        trace(ctx, shape)?;
        ctx.clip();

        ctx.save();
        ctx.reset_transform()?;
        ctx.draw_image_with_html_canvas_element(&self.frost, 0.0, 0.0)?;
        ctx.restore();

        // La franja del borde enseña lo de detrás ampliado, como una lente.
        if let Some(pattern) =
            ctx.create_pattern_with_html_canvas_element(&self.rim, "no-repeat")?
        {
            let scale = ctx.get_transform()?.a();
            ctx.save();
            ctx.begin_path();
            trace(ctx, shape)?;
            ctx.reset_transform()?;
            ctx.set_line_width(BAND * scale);
            ctx.set_stroke_style_canvas_pattern(&pattern);
            ctx.stroke();
            ctx.restore();
        }

        ctx.begin_path();
        trace(ctx, shape)?;
        ctx.set_fill_style_str(if dark {
            "rgba(34, 34, 44, 0.46)"
        } else {
            "rgba(250, 250, 253, 0.48)"
        });
        ctx.fill();

        for light in lights {
            let (x, y) = light.center;
            let glow = ctx.create_radial_gradient(x, y, 0.0, x, y, light.radius)?;
            let alpha = 0.26 * light.strength;
            glow.add_color_stop(0.0, &format!("rgba(255, 255, 255, {alpha})"))?;
            glow.add_color_stop(1.0, "rgba(255, 255, 255, 0)")?;
            ctx.set_fill_style_canvas_gradient(&glow);
            ctx.fill();
        }

        // El filo: un resplandor suave hacia dentro, el hilo y la luz de arriba.
        let strength = if dark { 0.45 } else { 1.0 };
        for (width, alpha) in [(9.0, 0.07), (4.0, 0.12), (1.6, 0.5)] {
            ctx.set_line_width(width);
            ctx.set_stroke_style_str(&format!("rgba(255, 255, 255, {})", alpha * strength));
            ctx.stroke();
        }
        ctx.translate(0.0, 1.3)?;
        ctx.begin_path();
        trace(ctx, shape)?;
        ctx.set_line_width(1.4);
        ctx.set_stroke_style_str(&format!("rgba(255, 255, 255, {})", 0.75 * strength));
        ctx.stroke();
        Ok(())
    }
}

fn trace(ctx: &CanvasRenderingContext2d, shape: &Shape) -> Result<(), JsValue> {
    match shape {
        Shape::Piece(panel) => {
            let b = panel.bounds;
            let (left, top) = (f64::from(b.x), f64::from(b.y));
            let (right, bottom) = (left + f64::from(b.width), top + f64::from(b.height));
            let radius = f64::from(panel.corner_radius);
            ctx.move_to(left + radius, top);
            ctx.arc_to(right, top, right, bottom, radius)?;
            ctx.arc_to(right, bottom, left, bottom, radius)?;
            ctx.arc_to(left, bottom, left, top, radius)?;
            ctx.arc_to(left, top, right, top, radius)?;
            ctx.close_path();
        }
        Shape::Fluid(outlines) => {
            for line in outlines.iter() {
                let mut points = line.iter().map(|&(x, y)| (f64::from(x), f64::from(y)));
                if let Some((x, y)) = points.next() {
                    ctx.move_to(x, y);
                    points.for_each(|(x, y)| ctx.line_to(x, y));
                    ctx.close_path();
                }
            }
        }
    }
    Ok(())
}

//! Escenario común de las demos de widgets: el fondo de escritorio, la tarjeta
//! con el tamaño y el estilo que pide el sitio, y lo que va dentro.

use dokka_liquid::Glide;
use dokka_scene::{Color, Rect, Shadow};
use dokka_web_canvas::{
    clip_rounded, paint_icon, paint_panel, paint_shadow, paint_text_optical, paint_veil,
    paint_wallpaper, site_is_dark,
};
use dokka_widgets::{
    WidgetLook, WidgetParts, WidgetSize, WidgetStyle, widget_card, widget_palette, widget_size,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

pub(crate) struct Stage {
    pub(crate) size: WidgetSize,
    look: WidgetLook,
    width: Glide,
    height: Glide,
    last_frame: Option<f64>,
}

impl Stage {
    pub(crate) fn new() -> Self {
        let size = widget_size(WidgetSize::Small);
        Self {
            size: WidgetSize::Small,
            look: WidgetLook::default(),
            width: Glide::at(size.width),
            height: Glide::at(size.height),
            last_frame: None,
        }
    }

    /// El aspecto elegido; claro u oscuro según la página.
    pub(crate) fn look(&self) -> WidgetLook {
        WidgetLook {
            dark: site_is_dark(),
            ..self.look
        }
    }

    /// Aplica lo que pide el sitio: tamaño, estilo o tinte.
    pub(crate) fn choose(&mut self, id: &str) -> bool {
        match id {
            "pequeno" => self.resize(WidgetSize::Small),
            "mediano" => self.resize(WidgetSize::Medium),
            "grande" => self.resize(WidgetSize::Large),
            "color" => self.look.style = WidgetStyle::FullColor,
            "claro" => self.look.style = WidgetStyle::Clear,
            "tintado" => self.look.style = WidgetStyle::Tinted,
            "morado" => self.look.tint = Color::rgba(150, 88, 170, 255),
            "azul" => self.look.tint = Color::rgba(40, 116, 220, 255),
            "verde" => self.look.tint = Color::rgba(44, 140, 90, 255),
            "naranja" => self.look.tint = Color::rgba(214, 116, 36, 255),
            _ => return false,
        }
        true
    }

    fn resize(&mut self, size: WidgetSize) {
        self.size = size;
        let target = widget_size(size);
        self.width.set_target(target.width);
        self.height.set_target(target.height);
    }

    /// La tarjeta ahora, centrada.
    fn card(&self, canvas: (f32, f32)) -> Rect {
        let (width, height) = (self.width.value(), self.height.value());
        Rect {
            x: (canvas.0 - width) / 2.0,
            y: (canvas.1 - height) / 2.0,
            width,
            height,
        }
    }

    /// Donde se coloca el contenido: el tamaño final, desde la misma esquina.
    pub(crate) fn content(&self, canvas: (f32, f32)) -> Rect {
        let target = widget_size(self.size);
        Rect {
            width: target.width,
            height: target.height,
            ..self.card(canvas)
        }
    }

    pub(crate) fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let wider = self.width.tick(seconds);
        let taller = self.height.tick(seconds);
        wider || taller
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        canvas: (f32, f32),
        parts: &WidgetParts,
    ) -> Result<(), JsValue> {
        let look = self.look();
        paint_wallpaper(ctx, canvas.0, canvas.1, look.dark)?;
        paint_card(ctx, &look, self.card(canvas), parts)
    }
}

/// Un widget completo en `bounds`: sombra, tarjeta y contenido recortado.
pub(crate) fn paint_card(
    ctx: &CanvasRenderingContext2d,
    look: &WidgetLook,
    bounds: Rect,
    parts: &WidgetParts,
) -> Result<(), JsValue> {
    let card = widget_card(look, bounds);
    let shadow = Shadow {
        color: Color::rgba(0, 0, 0, 70),
        blur: 30.0,
        offset: (0.0, 10.0),
    };
    paint_shadow(ctx, &card, &shadow)?;
    if widget_palette(look).blurs {
        paint_veil(ctx, &card)?;
    } else {
        paint_panel(ctx, &card)?;
    }
    ctx.save();
    let painted =
        clip_rounded(ctx, card.bounds, card.corner_radius).and_then(|()| paint_content(ctx, parts));
    ctx.restore();
    painted
}

fn paint_content(ctx: &CanvasRenderingContext2d, parts: &WidgetParts) -> Result<(), JsValue> {
    for panel in &parts.panels {
        paint_panel(ctx, panel)?;
    }
    for icon in &parts.icons {
        paint_icon(ctx, icon)?;
    }
    for text in &parts.texts {
        paint_text_optical(ctx, text)?;
    }
    Ok(())
}

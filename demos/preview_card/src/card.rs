//! La tarjeta agrupada pintada: ventanas, difuminado, textos y botones.

use dokka_preview_card::{
    MediaIcons, NowPlaying, PreviewWindow, STACK_RADIUS, WindowButtonIcons, stack_blur,
    stack_button_icons, stack_dots, stack_media_icons, stack_media_pill, stack_size,
    stack_thumbnails, stack_title,
};
use dokka_scene::{Color, Panel, Rect, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_drop, paint_icon, paint_panel, paint_shadow, paint_text,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::layer::Layer;
use crate::windows;

/// Pinta en `done` la ventana `id` ya con su difuminado y su velo; `sharp` es
/// el lienzo de trabajo. Se hace una vez por ventana.
pub(crate) fn bake(sharp: &mut Layer, done: &mut Layer, id: u64) -> Result<(), JsValue> {
    let size = stack_size();
    let area = Rect {
        x: 0.0,
        y: 0.0,
        width: size.width,
        height: size.height,
    };
    sharp.clear((area.width, area.height))?;
    windows::paint(&sharp.ctx, id, area)?;
    done.clear((area.width, area.height))?;
    let ctx = &done.ctx;
    sharp.blit(ctx, 0.0, 0.0)?;
    for band in stack_blur(area) {
        ctx.save();
        let painted = clip_rounded(ctx, band.bounds, 0.0).and_then(|()| {
            ctx.set_filter(&format!("blur({:.1}px)", band.radius));
            sharp.blit(ctx, 0.0, 0.0)
        });
        ctx.restore();
        painted?;
    }
    // Un velo oscuro bajo los textos, que se lean sobre cualquier ventana.
    let top = f64::from(area.height - 100.0);
    let veil = ctx.create_linear_gradient(0.0, top, 0.0, f64::from(area.height));
    veil.add_color_stop(0.0, "rgba(0, 0, 0, 0)")?;
    veil.add_color_stop(1.0, "rgba(0, 0, 0, 0.62)")?;
    ctx.set_fill_style_canvas_gradient(&veil);
    ctx.fill_rect(0.0, top, area.width.into(), 100.0);
    Ok(())
}

pub(crate) struct Card<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) buttons: &'a WindowButtonIcons,
    pub(crate) media_icons: &'a MediaIcons,
    pub(crate) bounds: Rect,
    pub(crate) windows: &'a [PreviewWindow],
    /// Las ventanas ya preparadas con `bake`.
    pub(crate) baked: &'a [(u64, Layer)],
    pub(crate) page: f32,
    pub(crate) media: Option<NowPlaying>,
    /// Con el cursor encima: si la ventana a la vista está fijada.
    pub(crate) hovered: Option<bool>,
}

impl Card<'_> {
    fn inside(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        let b = self.bounds;
        for thumbnail in stack_thumbnails(b, self.windows, self.page) {
            if let Some((_, layer)) = self.baked.iter().find(|(id, _)| *id == thumbnail.window) {
                layer.blit(ctx, thumbnail.bounds.x, thumbnail.bounds.y)?;
            }
        }

        let count = self.windows.len();
        let at = (self.page.round().max(0.0) as usize).min(count.saturating_sub(1));
        if let Some(window) = self.windows.get(at) {
            let title = stack_title(b, &window.title, count, self.media.is_some());
            paint_text(ctx, &title)?;
        }
        for dot in stack_dots(b, count, self.page) {
            paint_panel(ctx, &dot)?;
        }
        if let Some(playing) = &self.media {
            paint_drop(ctx, &stack_media_pill(b, count))?;
            for icon in stack_media_icons(self.theme, self.media_icons, b, count, playing) {
                paint_icon(ctx, &icon)?;
            }
        }
        if let Some(pinned) = self.hovered {
            for icon in stack_button_icons(self.theme, self.buttons, b, pinned) {
                paint_icon(ctx, &icon)?;
            }
        }
        Ok(())
    }

    pub(crate) fn paint(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        let clear = Color::rgba(255, 255, 255, 0);
        let edge = Panel {
            bounds: self.bounds,
            corner_radius: STACK_RADIUS,
            border_width: 1.2,
            tint: clear,
            border: Color::rgba(255, 255, 255, 150),
        };
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 110),
            blur: 34.0,
            offset: (0.0, 14.0),
        };
        paint_shadow(ctx, &edge, &shadow)?;
        ctx.save();
        let painted = clip_rounded(ctx, self.bounds, STACK_RADIUS).and_then(|()| self.inside(ctx));
        ctx.restore();
        painted?;
        paint_panel(ctx, &edge)
    }
}

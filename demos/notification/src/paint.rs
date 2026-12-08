//! El escritorio, las notificaciones arriba a la derecha y el botón de abajo.

use dokka_liquid::Glide;
use dokka_notification::{
    NOTIFICATION_STACK_GAP, NOTIFICATION_WIDTH, NotificationBloom, NotificationHeader,
    NotificationHit, NotificationParts, NotificationProps, notification, notification_header,
    notification_stack,
};
use dokka_scene::{Color, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_drop, paint_icon, paint_panel, paint_shadow, paint_text, paint_wallpaper,
    site_is_dark, text_width,
};
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule};

use crate::gather::{Picture, desktop};
use crate::messages::app_icon;
use crate::state::{FULL, NotificationDemo, Shown, Style, Target};

const MARGIN: f32 = 18.0;
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 46),
    blur: 22.0,
    offset: (0.0, 8.0),
};

/// El cristal, a medio camino: deja ver el fondo sin perder la letra.
fn colors(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.menu.background = Color::rgba(52, 52, 60, 176);
        theme.menu.border = Color::rgba(255, 255, 255, 50);
        theme.menu.text = Color::rgba(245, 245, 248, 255);
    } else {
        theme.menu.background = Color::rgba(248, 248, 252, 186);
        theme.menu.border = Color::rgba(255, 255, 255, 200);
        theme.menu.text = Color::rgba(28, 28, 32, 255);
    }
    theme
}

/// Pinta con la opacidad `alpha` y deja el lienzo como estaba.
fn with_alpha(
    ctx: &CanvasRenderingContext2d,
    alpha: f32,
    paint: impl FnOnce() -> Result<(), JsValue>,
) -> Result<(), JsValue> {
    ctx.save();
    ctx.set_global_alpha(f64::from(alpha.clamp(0.0, 1.0)));
    let painted = paint();
    ctx.restore();
    painted
}

fn card(
    ctx: &CanvasRenderingContext2d,
    parts: &NotificationParts,
    opacity: f32,
    content: f32,
) -> Result<(), JsValue> {
    with_alpha(ctx, opacity, || {
        paint_shadow(ctx, &parts.glass, &SHADOW)?;
        paint_drop(ctx, &parts.glass)
    })?;
    ctx.save();
    let painted = clip_rounded(ctx, parts.glass.bounds, parts.glass.corner_radius)
        .and_then(|()| inside(ctx, parts, opacity * content));
    ctx.restore();
    painted?;
    let Some(close) = &parts.close else {
        return Ok(());
    };
    let alpha = opacity * content * close.opacity;
    with_alpha(ctx, alpha, || {
        paint_shadow(ctx, &close.glass, &SHADOW)?;
        paint_drop(ctx, &close.glass)
    })?;
    with_alpha(ctx, alpha * close.icon_opacity, || {
        paint_icon(ctx, &close.icon)
    })?;
    with_alpha(ctx, alpha * close.label_opacity, || {
        paint_text(ctx, &close.label)
    })
}

/// Deja fuera de lo que se pinte la silueta de `over`: así las de detrás solo
/// asoman y el cristal de delante no se vuelve blanco al desenfocarlas.
fn cut_out(ctx: &CanvasRenderingContext2d, over: &Panel, size: (f32, f32)) -> Result<(), JsValue> {
    let b = over.bounds;
    let (left, top) = (f64::from(b.x), f64::from(b.y));
    let (right, bottom) = (f64::from(b.x + b.width), f64::from(b.y + b.height));
    let radius = f64::from(over.corner_radius);
    ctx.begin_path();
    ctx.rect(0.0, 0.0, f64::from(size.0), f64::from(size.1));
    ctx.move_to(left + radius, top);
    ctx.arc_to(right, top, right, bottom, radius)?;
    ctx.arc_to(right, bottom, left, bottom, radius)?;
    ctx.arc_to(left, bottom, left, top, radius)?;
    ctx.arc_to(left, top, right, top, radius)?;
    ctx.close_path();
    ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
    Ok(())
}

fn inside(
    ctx: &CanvasRenderingContext2d,
    parts: &NotificationParts,
    alpha: f32,
) -> Result<(), JsValue> {
    with_alpha(ctx, alpha, || {
        paint_icon(ctx, &parts.icon)?;
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    })?;
    with_alpha(ctx, alpha * parts.row_opacity, || {
        for (panel, text) in &parts.actions {
            paint_panel(ctx, panel)?;
            paint_text(ctx, text)?;
        }
        if let Some((panel, arrow)) = &parts.send {
            paint_panel(ctx, panel)?;
            paint_icon(ctx, arrow)?;
        }
        let Some(field) = &parts.reply else {
            return Ok(());
        };
        let mut pill = field.panel;
        pill.corner_radius = pill.bounds.height / 2.0;
        paint_panel(ctx, &pill)?;
        ctx.save();
        let written = clip_rounded(ctx, field.clip, 0.0).and_then(|()| {
            if let Some(selection) = &field.selection {
                paint_panel(ctx, selection)?;
            }
            paint_text(ctx, &field.text)?;
            if let Some(caret) = &field.caret {
                paint_panel(ctx, caret)?;
            }
            Ok(())
        });
        ctx.restore();
        written?;
        match &field.clear {
            Some(clear) => paint_icon(ctx, clear),
            None => Ok(()),
        }
    })
}

/// Una que brota: el cristal cambia de tamaño y lo de dentro con él.
fn bloom_card(
    ctx: &CanvasRenderingContext2d,
    parts: &NotificationParts,
    bloom: &NotificationBloom,
) -> Result<(), JsValue> {
    let (scale, opacity) = (bloom.scale(), bloom.opacity());
    if opacity <= 0.0 {
        return Ok(());
    }
    let b = parts.glass.bounds;
    let (cx, cy) = (b.x + b.width / 2.0, b.y + b.height / 2.0);
    // El cristal se escala por su geometría: su desenfoque no admite transformar.
    let mut glass = parts.glass;
    glass.bounds = Rect {
        x: cx - b.width * scale / 2.0,
        y: cy - b.height * scale / 2.0,
        width: b.width * scale,
        height: b.height * scale,
    };
    glass.corner_radius *= scale;
    with_alpha(ctx, opacity, || {
        paint_shadow(ctx, &glass, &SHADOW)?;
        paint_drop(ctx, &glass)
    })?;
    ctx.save();
    let painted = ctx
        .translate(f64::from(cx), f64::from(cy))
        .and_then(|()| ctx.scale(f64::from(scale), f64::from(scale)))
        .and_then(|()| ctx.translate(f64::from(-cx), f64::from(-cy)))
        .and_then(|()| {
            if bloom.blur() > 0.1 {
                ctx.set_filter(&format!("blur({}px)", bloom.blur()));
            }
            inside(ctx, parts, opacity)?;
            match &parts.close {
                Some(close) => {
                    let alpha = opacity * close.opacity;
                    with_alpha(ctx, alpha, || paint_panel(ctx, &close.glass))?;
                    with_alpha(ctx, alpha, || paint_icon(ctx, &close.icon))
                }
                None => Ok(()),
            }
        });
    ctx.restore();
    painted
}

fn header(
    ctx: &CanvasRenderingContext2d,
    header: &NotificationHeader,
    over: bool,
) -> Result<(), JsValue> {
    with_alpha(ctx, header.opacity, || {
        paint_text(ctx, &header.name)?;
        let mut less = header.less;
        if over {
            less.tint.alpha = 235;
        }
        paint_drop(ctx, &less)?;
        paint_text(ctx, &header.label)
    })
}

impl NotificationDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        let theme = colors(dark);
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let blooms = self.style == Style::Bloom;
        if blooms {
            desktop(ctx, size.0)?;
        }
        self.again_button(ctx, &theme, size)?;

        let measure = |text: &str, points: f32, bold: bool| {
            text_width(ctx, text, points, bold).unwrap_or(0.0)
        };
        let x = if size.0 < NOTIFICATION_WIDTH + MARGIN * 2.0 {
            (size.0 - NOTIFICATION_WIDTH) / 2.0
        } else {
            size.0 - NOTIFICATION_WIDTH - MARGIN
        };
        let blink = (self.clock % 1.0) < 0.55;
        // El efecto mueve lo ya pintado; las notificaciones van encima.
        if let Some(frame) = self.ripple.as_ref().and_then(|ripple| ripple.frame()) {
            if !self.picture.as_ref().is_some_and(|p| p.fits(size)) {
                self.picture = Some(Picture::take(ctx, size)?);
            }
            if let Some(picture) = &self.picture {
                let center = (x + NOTIFICATION_WIDTH / 2.0, MARGIN + 34.0);
                picture.paint(ctx, &frame, center)?;
            }
        }
        let build = |item: &crate::state::Item, top: f32| {
            let writing = self.reply.as_ref().filter(|(id, _)| *id == item.id);
            let hovered_action = match self.hovered {
                Some(Target::Card(id, NotificationHit::Action(at))) if id == item.id => Some(at),
                _ => None,
            };
            let actions: &[&str] = if self.style == Style::Actions {
                &["Responder", "Posponer"]
            } else {
                &[]
            };
            let props = NotificationProps {
                title: item.message.title,
                subtitle: item.message.subtitle,
                body: item.message.body,
                icon: Some(app_icon(item.message.app)),
                actions,
                reply: writing.map(|(_, edit)| edit),
                caret_visible: blink,
                reveal: item.motion.reveal(),
                clear_all: item.clear.value() / FULL,
                hovered_action,
            };
            // La que se desvanece no se mueve de su sitio.
            let offset = if item.fades() {
                0.0
            } else {
                item.motion.offset()
            };
            notification(&theme, &props, x + offset, top, &measure)
        };

        let open = self.open.value() / FULL;
        let stacked = self.style == Style::Stacked;
        let head = notification_header(&theme, "Mensajes", x, MARGIN, open, &measure);
        let top = MARGIN + if stacked { head.height } else { 0.0 };
        let heights: Vec<f32> = self
            .items
            .iter()
            .map(|item| build(item, 0.0).glass.bounds.height)
            .collect();
        let slots = notification_stack(&heights, if stacked { open } else { 1.0 });

        // Dónde le toca a cada una; las que se van no ocupan sitio.
        let mut listed = top;
        let mut targets = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let slot = slots.get(index).copied();
            if stacked && !self.opened {
                targets.push(top + slot.map_or(0.0, |s| s.y));
            } else {
                targets.push(listed);
                if !item.motion.is_leaving() {
                    listed += heights.get(index).copied().unwrap_or(0.0) + NOTIFICATION_STACK_GAP;
                }
            }
        }
        for (item, target) in self.items.iter_mut().zip(targets) {
            item.y
                .get_or_insert_with(|| Glide::at(target))
                .set_target(target);
        }

        let mut cards = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let at = item.y.map_or(top, |y| y.value());
            let mut parts = build(item, at);
            let Some(slot) = slots.get(index) else {
                continue;
            };
            if stacked {
                parts.glass.bounds.x += slot.inset;
                parts.glass.bounds.width -= slot.inset * 2.0;
                parts.glass.bounds.height = slot.height;
            }
            let (opacity, content) = if stacked {
                (slot.opacity, slot.content)
            } else {
                (1.0, 1.0)
            };
            cards.push((item.id, parts, opacity, content));
        }
        // La de arriba tapa a las siguientes.
        for (index, (_, parts, opacity, content)) in cards.iter().enumerate().rev() {
            ctx.save();
            let painted = cards
                .iter()
                .take(if stacked { index } else { 0 })
                .try_for_each(|(_, over, ..)| cut_out(ctx, &over.glass, size))
                .and_then(
                    |()| match self.items.get(index).and_then(|item| item.bloom) {
                        Some(bloom) => bloom_card(ctx, parts, &bloom),
                        None => card(ctx, parts, *opacity, *content),
                    },
                );
            ctx.restore();
            painted?;
        }
        self.less = None;
        if stacked && open > 0.01 && !self.items.is_empty() {
            header(ctx, &head, self.hovered == Some(Target::Less))?;
            self.less = Some(head.less.bounds);
        }
        self.shown = cards
            .into_iter()
            .map(|(id, parts, ..)| Shown { id, parts })
            .collect();
        Ok(())
    }

    fn again_button(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let label = match self.style {
            Style::Banner | Style::Bloom => "Enviar notificación",
            _ => "Volver a empezar",
        };
        let width = text_width(ctx, label, 13.0, false)? + 36.0;
        self.again = Rect {
            x: (size.0 - width) / 2.0,
            y: size.1 - 52.0,
            width,
            height: 32.0,
        };
        let mut glass = Panel {
            bounds: self.again,
            corner_radius: 16.0,
            border_width: 1.0,
            tint: theme.menu.background,
            border: theme.menu.border,
        };
        if self.hovered == Some(Target::Again) {
            glass.tint.alpha = 230;
        }
        paint_shadow(ctx, &glass, &SHADOW)?;
        paint_drop(ctx, &glass)?;
        paint_text(
            ctx,
            &Text {
                x: self.again.x + width / 2.0,
                center_y: self.again.y + 16.0,
                content: label.to_owned(),
                size: 13.0,
                is_bold: false,
                color: theme.menu.text,
                align: TextAlign::Center,
            },
        )
    }
}

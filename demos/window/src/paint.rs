//! El escritorio y la ventana encima.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shadow, Shape, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    paint_icon, paint_panel, paint_shadow, paint_text, paint_wallpaper, site_is_dark,
};
use dokka_window::{WindowParts, WindowProps, WindowStyle, window};
use dokka_window_controls::TrafficButtons;
use lucide_icons::Icon as Lucide;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::state::{FULL, WindowDemo};

/// El tema claro tal cual, o con la ventana oscura y la letra blanca.
fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        let white = |alpha| Color::rgba(255, 255, 255, alpha);
        theme.settings.window = Color::rgba(34, 34, 38, 255);
        theme.settings.window_border = white(45);
        theme.settings.row_text = white(255);
        theme.settings.traffic_inactive = white(55);
    }
    theme
}

impl WindowDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let to = self.place(size);
        let bounds = self.shown(to);
        let away = (self.gone.value() / FULL).clamp(0.0, 1.0);
        if away > 0.99 {
            return paint_text(
                ctx,
                &Text {
                    x: size.0 / 2.0,
                    center_y: size.1 / 2.0,
                    content: "Haz clic para abrirla".to_owned(),
                    size: 13.0,
                    is_bold: true,
                    color: Color::rgba(255, 255, 255, 230),
                    align: TextAlign::Center,
                },
            );
        }
        let theme = theme(dark);
        let title = match self.style {
            WindowStyle::Toolbar => "Documentos",
            WindowStyle::Title => "Información",
            WindowStyle::Panel => "Colores",
        };
        let parts = window(
            &theme,
            &TrafficButtons::new(&theme),
            bounds,
            &WindowProps {
                title,
                style: self.style,
                corner: self.corner,
                active: self.active,
                over_controls: self.over_controls,
            },
        );
        ctx.save();
        let painted = self.leave(ctx, bounds, away).and_then(|()| {
            paint_shadow(ctx, &parts.frame, &parts.shadow)?;
            paint_panel(ctx, &parts.frame)?;
            for control in &parts.controls {
                paint_icon(ctx, control)?;
            }
            paint_text(ctx, &parts.title)?;
            if self.style == WindowStyle::Toolbar {
                tools(ctx, &parts, dark, self.active)?;
            }
            measure(ctx, &parts, &theme)
        });
        ctx.restore();
        painted
    }

    /// Al cerrarla se encoge y se funde; al guardarla, además, baja.
    fn leave(
        &self,
        ctx: &CanvasRenderingContext2d,
        bounds: Rect,
        away: f32,
    ) -> Result<(), JsValue> {
        if away <= 0.0 {
            return Ok(());
        }
        let x = f64::from(bounds.x + bounds.width / 2.0);
        let y = f64::from(bounds.y + bounds.height / 2.0);
        let away = f64::from(away);
        let (shrink, fall) = if self.minimized {
            (0.8, 220.0)
        } else {
            (0.08, 0.0)
        };
        ctx.set_global_alpha(1.0 - away);
        ctx.translate(x, y + fall * away)?;
        ctx.scale(1.0 - shrink * away, 1.0 - shrink * away)?;
        ctx.translate(-x, -y)
    }
}

/// Cuánto mide, para verlo al agrandarla.
fn measure(
    ctx: &CanvasRenderingContext2d,
    parts: &WindowParts,
    theme: &Theme,
) -> Result<(), JsValue> {
    let frame = parts.frame.bounds;
    paint_text(
        ctx,
        &Text {
            x: parts.content.x + parts.content.width / 2.0,
            center_y: parts.content.y + parts.content.height / 2.0,
            content: format!(
                "{} × {} · esquina {}",
                frame.width.round(),
                frame.height.round(),
                parts.frame.corner_radius
            ),
            size: 13.0,
            is_bold: false,
            color: Color {
                alpha: 110,
                ..theme.settings.row_text
            },
            align: TextAlign::Center,
        },
    )
}

/// Los botones de muestra de la barra de herramientas.
fn tools(
    ctx: &CanvasRenderingContext2d,
    parts: &WindowParts,
    dark: bool,
    active: bool,
) -> Result<(), JsValue> {
    let side = 36.0;
    let right = parts.bar.x + parts.bar.width - 14.0;
    let top = parts.bar.y + (parts.bar.height - side) / 2.0;
    let white = |alpha| Color::rgba(255, 255, 255, alpha);
    let (tint, border) = if dark {
        (white(20), white(40))
    } else {
        (white(255), Color::rgba(0, 0, 0, 14))
    };
    let shadow = Shadow {
        color: Color::rgba(0, 0, 0, 28),
        blur: 14.0,
        offset: (0.0, 4.0),
    };
    let alpha = if active { 215 } else { 90 };
    let ink = if dark {
        white(alpha)
    } else {
        Color::rgba(30, 30, 34, alpha)
    };
    let groups: [(f32, &[Lucide]); 3] = [
        (side + 8.0 + 72.0 + 8.0 + side, &[Lucide::SquarePen]),
        (72.0 + 8.0 + side, &[Lucide::Share, Lucide::Tag]),
        (side, &[Lucide::Search]),
    ];
    for (from_right, icons) in groups {
        let width = side * icons.len() as f32;
        let capsule = Panel {
            bounds: Rect {
                x: right - from_right,
                y: top,
                width,
                height: side,
            },
            corner_radius: side / 2.0,
            border_width: 1.0,
            tint,
            border,
        };
        if !dark {
            paint_shadow(ctx, &capsule, &shadow)?;
        }
        paint_panel(ctx, &capsule)?;
        for (index, icon) in icons.iter().enumerate() {
            let glyph = 17.0;
            paint_icon(
                ctx,
                &Icon {
                    x: capsule.bounds.x + side * index as f32 + (side - glyph) / 2.0,
                    y: top + (side - glyph) / 2.0,
                    side: glyph,
                    image: Some(IconImage::Drawing(Arc::new(Drawing {
                        shapes: vec![Shape::Glyph {
                            glyph: icon.unicode(),
                            x: 50.0,
                            y: 50.0,
                            size: 100.0,
                            color: ink,
                        }],
                    }))),
                    placeholder: Color::rgba(0, 0, 0, 0),
                    placeholder_radius: 0.0,
                },
            )?;
        }
    }
    Ok(())
}

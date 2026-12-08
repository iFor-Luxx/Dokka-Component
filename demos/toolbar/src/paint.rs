//! El fondo, la ventana, su contenido y la barra encima.

use dokka_scene::{Color, Divider, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::Theme;
use dokka_toolbar::{
    ToolbarBackdrop, ToolbarPiece, toolbar, toolbar_backdrop, toolbar_press, toolbar_slide,
};
use dokka_web_canvas::{
    clip_rounded, paint_divider, paint_drop, paint_gradual_blur, paint_icon, paint_panel,
    paint_shadow, paint_text, paint_wallpaper, site_is_dark, text_width,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::state::ToolbarDemo;

const RADIUS: f32 = 26.0;
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 80),
    blur: 40.0,
    offset: (0.0, 18.0),
};
const GLASS_SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 36),
    blur: 14.0,
    offset: (0.0, 4.0),
};

/// El tema de la barra y su menú, y el color de la ventana.
pub(crate) fn colors(dark: bool) -> (Theme, Color) {
    let mut theme = dokka_theme::light();
    if dark {
        theme.menu.background = Color::rgba(60, 60, 68, 150);
        theme.menu.border = Color::rgba(255, 255, 255, 45);
        theme.menu.text = Color::rgba(245, 245, 248, 255);
        (theme, Color::rgba(28, 28, 32, 255))
    } else {
        theme.menu.background = Color::rgba(255, 255, 255, 165);
        theme.menu.border = Color::rgba(0, 0, 0, 24);
        theme.menu.text = Color::rgba(30, 30, 34, 255);
        (theme, Color::rgba(255, 255, 255, 255))
    }
}

fn piece(ctx: &CanvasRenderingContext2d, piece: &ToolbarPiece) -> Result<(), JsValue> {
    ctx.save();
    ctx.set_global_alpha(f64::from(piece.opacity));
    let painted = solid(ctx, piece);
    ctx.restore();
    painted
}

fn solid(ctx: &CanvasRenderingContext2d, piece: &ToolbarPiece) -> Result<(), JsValue> {
    paint_shadow(ctx, &piece.glass, &GLASS_SHADOW)?;
    paint_drop(ctx, &piece.glass)?;
    for plate in &piece.plates {
        paint_panel(ctx, plate)?;
    }
    ctx.set_global_alpha(f64::from(piece.opacity * piece.content));
    for icon in &piece.icons {
        paint_icon(ctx, icon)?;
    }
    for text in &piece.texts {
        paint_text(ctx, text)?;
    }
    if let Some(lens) = &piece.lens {
        paint_shadow(ctx, lens, &GLASS_SHADOW)?;
        paint_panel(ctx, lens)?;
    }
    Ok(())
}

impl ToolbarDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        let (theme, back) = colors(dark);
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let window = ToolbarDemo::window_bounds(size);
        let frame = Panel {
            bounds: window,
            corner_radius: RADIUS,
            border_width: 1.0,
            tint: back,
            border: Color::rgba(120, 120, 128, 90),
        };
        paint_shadow(ctx, &frame, &SHADOW)?;
        paint_panel(ctx, &frame)?;
        self.query_width = text_width(ctx, &self.query, 13.0, false)?;
        ctx.save();
        let painted =
            clip_rounded(ctx, window, RADIUS).and_then(|()| self.inside(ctx, &theme, back, size));
        ctx.restore();
        painted?;
        if let Some(menu) = &self.menu {
            // El menú, más denso que la barra: tiene que leerse sobre cualquier cosa.
            let mut dense = theme.clone();
            dense.menu.background.alpha = 222;
            menu.paint(ctx, &dense, window)?;
        }
        Ok(())
    }

    fn inside(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        back: Color,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        self.content(theme.menu.text, size).paint(ctx)?;
        let groups = self.groups();
        let props = self.props(size, &groups);
        match toolbar_backdrop(props.bounds, self.background, back) {
            ToolbarBackdrop::Fade(veil) => paint_gradual_blur(ctx, &veil)?,
            ToolbarBackdrop::Solid { panel, line } => {
                paint_drop(ctx, &panel)?;
                paint_divider(
                    ctx,
                    &Divider {
                        bounds: line.bounds,
                        color: line.tint,
                    },
                );
            }
        }
        let parts = toolbar(theme, &props);
        for text in &parts.title {
            paint_text(ctx, text)?;
        }
        for mut glass in parts.pieces {
            if let Some(group) = glass.group {
                if let Some(glide) = self.glide(group) {
                    toolbar_slide(theme, &props, &mut glass, glide);
                }
                if let Some(press) = self.presses.get(group) {
                    toolbar_press(&mut glass, press);
                }
            }
            piece(ctx, &glass)?;
        }
        if let Some(cursor) = parts.cursor {
            let color = theme.menu.text;
            paint_panel(
                ctx,
                &Panel {
                    bounds: cursor,
                    corner_radius: 0.0,
                    border_width: 0.0,
                    tint: color,
                    border: color,
                },
            )?;
        }
        if let Some((message, _)) = &self.notice {
            note(ctx, theme, ToolbarDemo::window_bounds(size), message)?;
        }
        Ok(())
    }
}

/// El aviso de lo que se ha pulsado, abajo.
fn note(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    window: Rect,
    message: &str,
) -> Result<(), JsValue> {
    let width = text_width(ctx, message, 13.0, false)? + 32.0;
    let bounds = Rect {
        x: window.x + (window.width - width) / 2.0,
        y: window.y + window.height - 48.0,
        width,
        height: 30.0,
    };
    let glass = Panel {
        bounds,
        corner_radius: 15.0,
        border_width: 1.0,
        tint: theme.menu.background,
        border: theme.menu.border,
    };
    paint_shadow(ctx, &glass, &GLASS_SHADOW)?;
    paint_drop(ctx, &glass)?;
    paint_text(
        ctx,
        &Text {
            x: bounds.x + width / 2.0,
            center_y: bounds.y + 15.0,
            content: message.to_owned(),
            size: 13.0,
            is_bold: false,
            color: theme.menu.text,
            align: TextAlign::Center,
        },
    )
}

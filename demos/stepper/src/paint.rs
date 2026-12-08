//! La ventana, las etiquetas, los campos y los steppers.

use dokka_scene::{Color, Rect, Shadow, Text, TextAlign};
use dokka_stepper::{StepperProps, StepperStyle, stepper};
use dokka_text_field::{TextFieldProps, text_field};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_drop, paint_icon, paint_panel, paint_shadow, paint_text, paint_wallpaper,
    site_is_dark, text_width,
};
use dokka_window::{WindowProps, window};
use dokka_window_controls::TrafficButtons;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::state::{Layout, StepperDemo};

fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let colors = &mut theme.settings;
    if dark {
        let white = |alpha| Color::rgba(255, 255, 255, alpha);
        colors.window = Color::rgba(32, 32, 36, 255);
        colors.window_border = white(45);
        colors.row_text = white(255);
        colors.card = white(34);
        colors.card_border = white(48);
        colors.divider = white(40);
        colors.selection = Color::rgba(10, 112, 235, 255);
    } else {
        colors.card = Color::rgba(255, 255, 255, 185);
        colors.card_border = Color::rgba(0, 0, 0, 26);
        colors.divider = Color::rgba(0, 0, 0, 34);
    }
    theme
}

impl StepperDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let theme = theme(dark);
        let layout = Layout::of(size);
        let frame = window(
            &theme,
            &TrafficButtons::new(&theme),
            layout.window,
            &WindowProps {
                title: "Imprimir",
                ..WindowProps::default()
            },
        );
        paint_shadow(ctx, &frame.frame, &frame.shadow)?;
        paint_panel(ctx, &frame.frame)?;
        for control in &frame.controls {
            paint_icon(ctx, control)?;
        }
        paint_text(ctx, &frame.title)?;
        for row in 0..self.items.len() {
            self.row(ctx, &theme, &layout, row)?;
        }
        Ok(())
    }

    fn row(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        layout: &Layout,
        row: usize,
    ) -> Result<(), JsValue> {
        let Some(item) = self.items.get(row) else {
            return Ok(());
        };
        let ink = theme.settings.row_text;
        let middle = layout.middle(row);
        let label = |x, content: String, align, color| Text {
            x,
            center_y: middle,
            content,
            size: 13.0,
            is_bold: false,
            color,
            align,
        };
        paint_text(
            ctx,
            &label(
                layout.column() - 12.0,
                item.label.to_owned(),
                TextAlign::Right,
                ink,
            ),
        )?;
        let focused = self.focused == Some(row);
        let mac = self.style == StepperStyle::Vertical;
        let control = layout.control(self.style, row);
        let soft = Color { alpha: 140, ..ink };
        if mac {
            self.field(ctx, theme, layout.field(row), row)?;
            let after = control.x + control.width + 8.0;
            paint_text(
                ctx,
                &label(after, item.unit.to_owned(), TextAlign::Left, soft),
            )?;
        } else {
            let value = format!("{} {}", item.value, item.unit);
            paint_text(ctx, &label(layout.column(), value, TextAlign::Left, ink))?;
        }
        let (at_max, at_min) = item.at();
        let parts = stepper(
            theme,
            control,
            &StepperProps {
                style: self.style,
                at_max,
                at_min,
                // El anillo solo con el teclado: con el ratón sobra.
                focused: focused && self.by_key && !self.typing,
                liquid: item.liquid,
            },
        );
        if let Some(ring) = &parts.ring {
            paint_panel(ctx, ring)?;
        }
        let glow = item.liquid.glow();
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 30 + (30.0 * glow) as u8),
            blur: 4.0 + 10.0 * glow,
            offset: (0.0, 1.0 + 3.0 * glow),
        };
        paint_shadow(ctx, &parts.capsule, &shadow)?;
        paint_drop(ctx, &parts.capsule)?;
        paint_panel(ctx, &parts.divider)?;
        for icon in &parts.icons {
            paint_icon(ctx, icon)?;
        }
        Ok(())
    }

    fn field(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        bounds: Rect,
        row: usize,
    ) -> Result<(), JsValue> {
        let Some(item) = self.items.get(row) else {
            return Ok(());
        };
        let typing = self.typing && self.focused == Some(row);
        let parts = text_field(
            theme,
            bounds,
            &item.edit,
            &TextFieldProps {
                placeholder: "",
                focused: typing,
                caret_visible: typing,
            },
            &|text| text_width(ctx, text, 14.0, false).unwrap_or(0.0),
        );
        if let Some(ring) = &parts.ring {
            paint_panel(ctx, ring)?;
        }
        paint_panel(ctx, &parts.panel)?;
        ctx.save();
        let inner = clip_rounded(ctx, parts.clip, 0.0).and_then(|()| {
            if let Some(selection) = parts.selection.as_ref().filter(|_| typing) {
                paint_panel(ctx, selection)?;
            }
            paint_text(ctx, &parts.text)?;
            parts
                .caret
                .as_ref()
                .map_or(Ok(()), |caret| paint_panel(ctx, caret))
        });
        ctx.restore();
        inner
    }
}

//! La ventana, las casillas, la muestra de texto y la lista de cristal.

use dokka_combo_box::{ComboProps, combo_box, combo_list};
use dokka_scene::{Color, Panel, Shadow, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, css_color, paint_frost, paint_icon, paint_panel, paint_shadow, paint_text,
    paint_wallpaper, site_is_dark, text_width,
};
use dokka_window::{WindowProps, window};
use dokka_window_controls::TrafficButtons;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::state::{ComboDemo, layout};

fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let colors = &mut theme.settings;
    if dark {
        let white = |alpha| Color::rgba(255, 255, 255, alpha);
        colors.window = Color::rgba(32, 32, 36, 255);
        colors.window_border = white(45);
        colors.row_text = white(255);
        colors.card = white(26);
        colors.card_border = white(36);
        colors.selection = Color::rgba(10, 112, 235, 255);
    } else {
        colors.card = Color::rgba(255, 255, 255, 215);
        colors.card_border = Color::rgba(0, 0, 0, 26);
    }
    theme
}

impl ComboDemo {
    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let theme = theme(dark);
        let layout = layout(size);
        let parts = window(
            &theme,
            &TrafficButtons::new(&theme),
            layout.window,
            &WindowProps {
                title: "Muestra",
                ..WindowProps::default()
            },
        );
        paint_shadow(ctx, &parts.frame, &parts.shadow)?;
        paint_panel(ctx, &parts.frame)?;
        for control in &parts.controls {
            paint_icon(ctx, control)?;
        }
        paint_text(ctx, &parts.title)?;
        self.paint_sample(ctx, &theme, size)?;

        let measure = |content: &str| text_width(ctx, content, 14.0, false).unwrap_or(0.0);
        for (index, (item, field)) in self.items.iter().zip(layout.fields).enumerate() {
            paint_text(
                ctx,
                &Text {
                    x: field.x - 10.0,
                    center_y: field.y + field.height / 2.0,
                    content: item.label.to_owned(),
                    size: 13.0,
                    is_bold: false,
                    color: theme.settings.row_text,
                    align: TextAlign::Right,
                },
            )?;
            let focused = self.focus == Some(index);
            let combo = combo_box(
                &theme,
                field,
                &item.edit,
                &ComboProps {
                    placeholder: "",
                    focused,
                    caret_visible: focused,
                    open: focused && self.open,
                },
                &measure,
            );
            if let Some(ring) = &combo.field.ring {
                paint_panel(ctx, ring)?;
            }
            paint_panel(ctx, &combo.field.panel)?;
            ctx.save();
            let inner = clip_rounded(ctx, combo.field.clip, 0.0).and_then(|()| {
                if let Some(selection) = &combo.field.selection {
                    paint_panel(ctx, selection)?;
                }
                paint_text(ctx, &combo.field.text)?;
                combo
                    .field
                    .caret
                    .as_ref()
                    .map_or(Ok(()), |caret| paint_panel(ctx, caret))
            });
            ctx.restore();
            inner?;
            paint_panel(ctx, &combo.button)?;
            paint_icon(ctx, &combo.chevron)?;
        }
        self.paint_list(ctx, &theme, size, dark)
    }

    /// El texto con la fuente y el tamaño elegidos, firmado en la ciudad.
    fn paint_sample(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let area = layout(size).sample;
        paint_panel(
            ctx,
            &Panel {
                bounds: area,
                corner_radius: 14.0,
                border_width: 1.0,
                tint: theme.settings.card,
                border: theme.settings.card_border,
            },
        )?;
        let [city, font, points] = &self.items;
        let points: f32 = points
            .value
            .replace(',', ".")
            .parse()
            .map_or(18.0, |value: f32| value.clamp(8.0, 40.0));
        // Solo letras y espacios: va dentro de la propiedad CSS.
        let family: String = font
            .value
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ')
            .collect();
        let middle = f64::from(area.x + area.width / 2.0);
        ctx.save();
        let drawn = clip_rounded(ctx, area, 14.0).and_then(|()| {
            ctx.set_font(&format!("{points}px \"{family}\", sans-serif"));
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            ctx.set_fill_style_str(&css_color(theme.settings.row_text));
            let y = f64::from(area.y + area.height / 2.0);
            let line = f64::from(points) * 0.8;
            ctx.fill_text("Saludos desde", middle, y - line)?;
            ctx.fill_text(&city.value, middle, y + line)
        });
        ctx.restore();
        drawn
    }

    fn paint_list(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
        dark: bool,
    ) -> Result<(), JsValue> {
        let Some(index) = self.focus.filter(|_| self.open) else {
            return Ok(());
        };
        let fields = layout(size).fields;
        let (Some(item), Some(field)) = (self.items.get(index), fields.get(index)) else {
            return Ok(());
        };
        let Some(list) = combo_list(
            theme,
            *field,
            item.options,
            &self.shown,
            self.highlighted,
            self.scroll,
            self.unfolded(),
        ) else {
            return Ok(());
        };
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 70),
            blur: 28.0,
            offset: (0.0, 10.0),
        };
        paint_shadow(ctx, &list.panel, &shadow)?;
        let glass = Panel {
            tint: Color {
                alpha: if dark { 185 } else { 175 },
                ..list.panel.tint
            },
            ..list.panel
        };
        // El desenfoque se recorta a las esquinas redondeadas.
        ctx.save();
        let frosted = clip_rounded(ctx, glass.bounds, glass.corner_radius)
            .and_then(|()| paint_frost(ctx, &glass, 22.0));
        ctx.restore();
        frosted?;
        ctx.save();
        let rows = clip_rounded(ctx, list.panel.bounds, list.panel.corner_radius).and_then(|()| {
            if let Some(highlight) = &list.highlight {
                paint_panel(ctx, highlight)?;
            }
            list.rows.iter().try_for_each(|row| paint_text(ctx, row))
        });
        ctx.restore();
        rows
    }
}

//! La ventana y, dentro, la lista o la tabla.

use dokka_scene::{Color, Rect};
use dokka_table::{TableProps, grouped_list, table};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_icon, paint_panel, paint_shadow, paint_text, paint_wallpaper, site_is_dark,
};
use dokka_window::{WindowProps, window};
use dokka_window_controls::TrafficButtons;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::data;
use crate::state::{Case, FULL, TableDemo};
use crate::tip;

const MARGIN: f32 = 20.0;

/// El tema claro, con la tabla sobre blanco, o el oscuro.
fn theme(dark: bool, case: Case) -> Theme {
    let mut theme = dokka_theme::light();
    let colors = &mut theme.settings;
    if dark {
        let white = |alpha| Color::rgba(255, 255, 255, alpha);
        colors.window = Color::rgba(32, 32, 36, 255);
        colors.window_border = white(45);
        colors.row_text = white(255);
        colors.card = white(14);
        colors.card_border = white(20);
        colors.divider = white(28);
        colors.hover = white(24);
        colors.selection = Color::rgba(10, 112, 235, 255);
    } else {
        colors.card = Color::rgba(255, 255, 255, 255);
        colors.card_border = Color::rgba(0, 0, 0, 16);
        colors.divider = Color::rgba(0, 0, 0, 24);
        if case != Case::Grouped {
            colors.window = Color::rgba(255, 255, 255, 255);
        }
    }
    theme
}

impl TableDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let theme = theme(dark, self.case);
        let width = (size.0 - MARGIN * 2.0).min(640.0);
        let bounds = Rect {
            x: ((size.0 - width) / 2.0).round(),
            y: MARGIN,
            width,
            height: size.1 - MARGIN * 2.0,
        };
        let title = match self.case {
            Case::Grouped => "Ajustes",
            Case::Columns => "Documentos",
            Case::Tree => "Proyecto",
        };
        let frame = window(
            &theme,
            &TrafficButtons::new(&theme),
            bounds,
            &WindowProps {
                title,
                ..WindowProps::default()
            },
        );
        paint_shadow(ctx, &frame.frame, &frame.shadow)?;
        ctx.save();
        let painted = clip_rounded(ctx, bounds, frame.frame.corner_radius).and_then(|()| {
            paint_panel(ctx, &frame.frame)?;
            if self.case == Case::Grouped {
                self.list(ctx, &theme, frame.content)?;
            } else {
                self.columns(ctx, &theme, frame.content)?;
            }
            for control in &frame.controls {
                paint_icon(ctx, control)?;
            }
            paint_text(ctx, &frame.title)
        });
        ctx.restore();
        painted?;
        self.advice(ctx, &theme, frame.bar, size.0, dark)
    }

    /// El botón de ayuda y su consejo, que va por encima de la ventana.
    fn advice(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        bar: Rect,
        screen_width: f32,
        dark: bool,
    ) -> Result<(), JsValue> {
        // En la lista agrupada no se eligen varias filas.
        if self.case == Case::Grouped {
            self.help = None;
            return Ok(());
        }
        let button = tip::button(bar);
        self.help = Some(button);
        tip::paint_button(ctx, button, dark, self.offered)?;
        let progress = (self.shown.value() / FULL).clamp(0.0, 1.0);
        if progress <= 0.01 {
            return Ok(());
        }
        let placed = tip::place(button, screen_width);
        self.tip = Some(placed);
        ctx.save();
        let painted = tip::paint(ctx, theme, placed, dark, progress);
        ctx.restore();
        painted
    }

    fn list(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        content: Rect,
    ) -> Result<(), JsValue> {
        let width = (content.width - 40.0).min(480.0);
        let area = Rect {
            x: content.x + (content.width - width) / 2.0,
            width,
            ..content
        };
        let parts = grouped_list(theme, area, &self.sections, self.marked, self.scroll);
        ctx.save();
        let painted = clip_rounded(ctx, parts.clip, 0.0).and_then(|()| {
            for panel in parts.cards.iter().chain(&parts.highlights) {
                paint_panel(ctx, panel)?;
            }
            for line in &parts.lines {
                paint_panel(ctx, line)?;
            }
            for icon in &parts.icons {
                paint_icon(ctx, icon)?;
            }
            for text in &parts.texts {
                paint_text(ctx, text)?;
            }
            Ok(())
        });
        ctx.restore();
        self.grouped = Some(parts);
        painted
    }

    fn columns(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        content: Rect,
    ) -> Result<(), JsValue> {
        if (self.fitted - content.width).abs() > 0.5 {
            self.fitted = content.width;
            self.columns = data::columns(self.case == Case::Tree, content.width - 20.0);
        }
        let parts = table(
            theme,
            content,
            &TableProps {
                columns: &self.columns,
                rows: &self.rows,
                selected: &self.selected,
                sort: Some(self.sort),
                scroll: self.scroll,
            },
        );
        for line in &parts.lines {
            paint_panel(ctx, line)?;
        }
        for icon in &parts.header_icons {
            paint_icon(ctx, icon)?;
        }
        for text in &parts.header {
            paint_text(ctx, text)?;
        }
        ctx.save();
        let painted = clip_rounded(ctx, parts.clip, 0.0).and_then(|()| {
            for back in &parts.backs {
                paint_panel(ctx, back)?;
            }
            for icon in &parts.icons {
                paint_icon(ctx, icon)?;
            }
            for text in &parts.texts {
                paint_text(ctx, text)?;
            }
            Ok(())
        });
        ctx.restore();
        self.table = Some(parts);
        painted
    }
}

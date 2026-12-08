//! Pinta las dos ventanas, el globo de muestras y lo que se lleva el cursor.

use dokka_color_well::{
    Layer, PickerProps, PickerTab, WellState, color_picker, color_well, picker_layout,
    swatch_popover,
};
use dokka_scene::{Color, Panel, Rect, Shadow, Size, Text, TextAlign};
use dokka_text_field::{TextFieldProps, text_field};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_fluid, paint_icon, paint_panel, paint_shadow, paint_text, paint_wallpaper,
    site_is_dark, text_width,
};
use dokka_window::{WindowProps, WindowStyle, window};
use dokka_window_controls::TrafficButtons;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::state::{NAMES, Open, WellDemo};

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
        colors.divider = white(30);
    } else {
        colors.card = Color::rgba(255, 255, 255, 215);
        colors.card_border = Color::rgba(0, 0, 0, 26);
        colors.divider = Color::rgba(0, 0, 0, 24);
    }
    theme
}

fn layers(ctx: &CanvasRenderingContext2d, layers: &[Layer]) -> Result<(), JsValue> {
    for layer in layers {
        match layer {
            Layer::Panel(panel) => paint_panel(ctx, panel)?,
            Layer::Icon(icon) => paint_icon(ctx, icon)?,
            Layer::Text(text) => paint_text(ctx, text)?,
            Layer::Clip {
                bounds,
                radius,
                panels,
            } => {
                ctx.save();
                let painted = clip_rounded(ctx, *bounds, *radius)
                    .and_then(|()| panels.iter().try_for_each(|p| paint_panel(ctx, p)));
                ctx.restore();
                painted?;
            }
        }
    }
    Ok(())
}

fn text(
    ctx: &CanvasRenderingContext2d,
    (x, center_y): (f32, f32),
    content: &str,
    size: f32,
    is_bold: bool,
    color: Color,
) -> Result<(), JsValue> {
    paint_text(
        ctx,
        &Text {
            x,
            center_y,
            content: content.to_owned(),
            size,
            is_bold,
            color,
            align: TextAlign::Left,
        },
    )
}

fn frame(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    title: &str,
    style: WindowStyle,
) -> Result<(), JsValue> {
    let parts = window(
        theme,
        &TrafficButtons::new(theme),
        bounds,
        &WindowProps {
            title,
            style,
            ..WindowProps::default()
        },
    );
    paint_shadow(ctx, &parts.frame, &parts.shadow)?;
    paint_panel(ctx, &parts.frame)?;
    for control in &parts.controls {
        paint_icon(ctx, control)?;
    }
    paint_text(ctx, &parts.title)
}

/// El color que hay pintado en el punto.
fn sample(
    ctx: &CanvasRenderingContext2d,
    size: (f32, f32),
    (x, y): (f32, f32),
) -> Result<Option<Color>, JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(None);
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let scale = f64::from(canvas.width()) / f64::from(size.0.max(1.0));
    let data = ctx.get_image_data(f64::from(x) * scale, f64::from(y) * scale, 1.0, 1.0)?;
    Ok(match data.data().0.as_slice() {
        [r, g, b, ..] => Some(Color::rgba(*r, *g, *b, 255)),
        _ => None,
    })
}

impl WellDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let theme = theme(dark);
        let layout = self.layout(size);
        let ink = theme.settings.row_text;
        let [back, front] = self.values.map(|value| value.to_color());

        frame(ctx, &theme, layout.main, "Tarjeta", WindowStyle::Toolbar)?;
        let card = layout.card;
        paint_panel(
            ctx,
            &Panel {
                bounds: card,
                corner_radius: 18.0,
                border_width: 1.0,
                tint: back,
                border: theme.settings.card_border,
            },
        )?;
        let x = card.x + 20.0;
        text(ctx, (x, card.y + 36.0), "Receta del día", 20.0, true, front)?;
        let lines = [
            "Pan de plátano con nueces.",
            "Listo en 50 minutos,",
            "para 8 porciones.",
        ];
        for (row, line) in lines.iter().enumerate() {
            let y = card.y + 70.0 + 22.0 * row as f32;
            text(ctx, (x, y), line, 14.0, false, front)?;
        }
        for (index, (well, name)) in layout.wells.iter().zip(NAMES).enumerate() {
            let middle = well.y + well.height / 2.0;
            text(ctx, (layout.main.x + 24.0, middle), name, 13.0, false, ink)?;
            let carried = self.carry.filter(|c| c.moved);
            let state = WellState {
                active: self.open != Open::Nothing && self.editing == index,
                hovered: self.hovered == Some(index),
                target: carried.is_some() && self.hovered == Some(index),
                chevron: !self.full,
            };
            let color = if index == 0 { back } else { front };
            layers(ctx, &color_well(&theme, *well, color, state))?;
        }

        self.paint_picker(ctx, &theme, size)?;
        self.paint_swatches(ctx, &theme, size, dark)?;

        if let Some(carry) = self.carry.filter(|c| c.moved) {
            let chip = Panel {
                bounds: Rect {
                    x: carry.at.0 - 12.0,
                    y: carry.at.1 - 12.0,
                    width: 24.0,
                    height: 24.0,
                },
                corner_radius: 7.0,
                border_width: 2.0,
                tint: carry.color,
                border: Color::rgba(255, 255, 255, 255),
            };
            let shadow = Shadow {
                color: Color::rgba(0, 0, 0, 90),
                blur: 12.0,
                offset: (0.0, 5.0),
            };
            paint_shadow(ctx, &chip, &shadow)?;
            paint_panel(ctx, &chip)?;
        }

        // Se mira el color antes de pintar la lupa encima.
        if let Some(at) = self.picking {
            self.sampled = sample(ctx, size, at)?;
            let loupe = Panel {
                bounds: Rect {
                    x: at.0 + 10.0,
                    y: at.1 - 50.0,
                    width: 40.0,
                    height: 40.0,
                },
                corner_radius: 20.0,
                border_width: 3.0,
                tint: self.sampled.unwrap_or(theme.settings.window),
                border: Color::rgba(255, 255, 255, 255),
            };
            let shadow = Shadow {
                color: Color::rgba(0, 0, 0, 100),
                blur: 14.0,
                offset: (0.0, 5.0),
            };
            paint_shadow(ctx, &loupe, &shadow)?;
            paint_panel(ctx, &loupe)?;
        }
        Ok(())
    }

    fn paint_picker(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let progress = self.progress();
        if progress <= 0.01 {
            return Ok(());
        }
        let layout = self.layout(size);
        let wheel = self.wheel();
        ctx.save();
        ctx.set_global_alpha(f64::from(progress));
        let painted = frame(ctx, theme, layout.panel, "Colores", WindowStyle::Panel)
            .and_then(|()| {
                let parts = color_picker(
                    theme,
                    layout.picker,
                    &PickerProps {
                        tab: self.tab,
                        value: self.current(),
                        wheel: &wheel,
                        saved: &self.saved,
                        picking: self.picking.is_some(),
                    },
                );
                layers(ctx, &parts)
            })
            .and_then(|()| self.paint_hex(ctx, theme, layout.picker));
        ctx.restore();
        painted
    }

    fn paint_hex(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        picker: Rect,
    ) -> Result<(), JsValue> {
        let Some(edit) = self
            .typing
            .as_ref()
            .filter(|_| self.tab == PickerTab::Sliders)
        else {
            return Ok(());
        };
        let mut solid = theme.clone();
        solid.settings.card = theme.settings.window;
        let parts = text_field(
            &solid,
            picker_layout(picker).hex,
            edit,
            &TextFieldProps {
                placeholder: "000000",
                focused: true,
                caret_visible: true,
            },
            &|content| text_width(ctx, content, 14.0, false).unwrap_or(0.0),
        );
        paint_panel(ctx, &parts.panel)?;
        ctx.save();
        let inner = clip_rounded(ctx, parts.clip, 0.0).and_then(|()| {
            if let Some(selection) = &parts.selection {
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

    fn paint_swatches(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
        dark: bool,
    ) -> Result<(), JsValue> {
        let Open::Swatches(index) = self.open else {
            return Ok(());
        };
        let layout = self.layout(size);
        let (Some(anchor), Some(value)) = (layout.wells.get(index), self.values.get(index)) else {
            return Ok(());
        };
        let screen = Size {
            width: size.0,
            height: size.1,
        };
        let parts = swatch_popover(theme, *anchor, screen, value.to_color());
        let glass = Panel {
            bounds: parts.popover.bounds,
            corner_radius: 0.0,
            border_width: 1.0,
            tint: if dark {
                Color::rgba(38, 34, 40, 205)
            } else {
                Color::rgba(244, 244, 246, 205)
            },
            border: Color::rgba(255, 255, 255, if dark { 80 } else { 255 }),
        };
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 80),
            blur: 34.0,
            offset: (0.0, 12.0),
        };
        paint_fluid(
            ctx,
            std::slice::from_ref(&parts.outline),
            &glass,
            Some(&shadow),
        )?;
        layers(ctx, &parts.layers)
    }
}

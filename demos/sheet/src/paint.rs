//! La ventana, su botón y la hoja encima.

use dokka_dropdown_list::{DropdownListProps, dropdown_list_menu};
use dokka_scene::{Color, Overlay, Panel, Rect, Shadow, Text, TextAlign};
use dokka_sheet::{SheetDrawer, SheetHit, SheetMotion, SheetParts, SheetProps, sheet};
use dokka_switch::{Lens, switch_liquid};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_icon, paint_lifted, paint_panel, paint_shadow, paint_text, paint_wallpaper,
    site_is_dark, text_width,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::cases::FOLDERS;
use crate::glass;
use crate::state::SheetDemo;

const MARGIN: f32 = 20.0;
const RADIUS: f32 = 26.0;
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 80),
    blur: 40.0,
    offset: (0.0, 18.0),
};

/// El tema de la hoja y el color de la ventana.
fn colors(dark: bool) -> (Theme, Color) {
    let mut theme = dokka_theme::light();
    if dark {
        theme.menu.background = Color::rgba(52, 52, 58, 214);
        theme.menu.border = Color::rgba(255, 255, 255, 60);
        theme.menu.text = Color::rgba(245, 245, 248, 255);
        (theme, Color::rgba(30, 30, 34, 255))
    } else {
        theme.menu.background = Color::rgba(240, 240, 243, 214);
        theme.menu.border = Color::rgba(255, 255, 255, 255);
        theme.menu.text = Color::rgba(24, 24, 28, 255);
        (theme, Color::rgba(255, 255, 255, 255))
    }
}

fn flat(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

impl SheetDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        let (theme, back) = colors(dark);
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let width = (size.0 - MARGIN * 2.0).min(620.0);
        let window = Rect {
            x: (size.0 - width) / 2.0,
            y: MARGIN,
            width,
            height: size.1 - MARGIN * 2.0,
        };
        self.window = window;
        let frame = flat(window, RADIUS, back);
        paint_shadow(ctx, &frame, &SHADOW)?;
        ctx.save();
        let painted = clip_rounded(ctx, window, RADIUS).and_then(|()| {
            paint_panel(ctx, &frame)?;
            self.contents(ctx, &theme, window)?;
            self.dialog(ctx, &theme, window)
        });
        ctx.restore();
        painted
    }

    /// Algo de ventana detrás: semáforo, fotos y el botón.
    fn contents(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        window: Rect,
    ) -> Result<(), JsValue> {
        let ink = theme.menu.text;
        let soft = |alpha| Color { alpha, ..ink };
        let lights = [
            Color::rgba(255, 95, 87, 255),
            Color::rgba(254, 188, 46, 255),
            Color::rgba(40, 200, 64, 255),
        ];
        for (index, color) in lights.into_iter().enumerate() {
            let bounds = Rect {
                x: window.x + 16.0 + 20.0 * index as f32,
                y: window.y + 16.0,
                width: 12.0,
                height: 12.0,
            };
            paint_panel(ctx, &flat(bounds, 6.0, color))?;
        }
        gallery(ctx, window, soft(24))?;
        let label = self.case.opener();
        let width = text_width(ctx, label, 13.0, false)? + 32.0;
        self.opener = Rect {
            x: window.x + (window.width - width) / 2.0,
            y: window.y + window.height - 46.0,
            width,
            height: 30.0,
        };
        let alpha = if self.over_opener { 44 } else { 26 };
        paint_panel(ctx, &flat(self.opener, 15.0, soft(alpha)))?;
        paint_text(
            ctx,
            &Text {
                x: self.opener.x + width / 2.0,
                center_y: self.opener.y + 15.0,
                content: label.to_owned(),
                size: 13.0,
                is_bold: false,
                color: ink,
                align: TextAlign::Center,
            },
        )
    }

    fn dialog(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        window: Rect,
    ) -> Result<(), JsValue> {
        if self.motion.is_none() && self.drawer.is_none() {
            return Ok(());
        }
        let measure = |content: &str, points: f32, bold: bool| {
            text_width(ctx, content, points, bold).unwrap_or(0.0)
        };
        let sample = self.sample();
        let pressed = match (self.held, self.hovered) {
            (Some(SheetHit::Button(held)), Some(SheetHit::Button(over))) if held == over => {
                Some(held)
            }
            _ => None,
        };
        let props = SheetProps {
            place: self.place(),
            fold: Some(1),
            title: sample.title,
            body: &sample.body,
            items: &sample.items,
            buttons: &sample.buttons,
            focused: self.field(),
            caret_visible: (self.clock % 1.0) < 0.55,
            hovered: self.hovered,
            pressed,
        };
        let mut parts = sheet(theme, &props, window, &measure);
        // Los interruptores en movimiento, como lente.
        for ((touch, panels), lens) in parts.switches.iter_mut().zip(&self.switches) {
            *panels = switch_liquid(theme, *touch, lens);
        }
        let natural = parts.glass.bounds.height;
        if let Some(drawer) = &mut self.drawer {
            if self.unsized_yet {
                *drawer = SheetDrawer::open(natural, parts.full);
                self.unsized_yet = false;
            }
            let drawer = *drawer;
            lower(ctx, &parts, &drawer, &self.switches, site_is_dark())?;
            self.shown = Some(parts);
            return Ok(());
        }
        let Some(motion) = &mut self.motion else {
            return Ok(());
        };
        if self.unsized_yet {
            *motion = SheetMotion::open(natural);
            self.unsized_yet = false;
        }
        motion.resize(natural);
        let motion = *motion;
        card(ctx, &parts, &motion, site_is_dark())?;
        self.shown = Some(parts);
        if let (Some(lit), Some(bounds)) = (self.menu, self.menu_bounds()) {
            let menu = dropdown_list_menu(
                theme,
                bounds,
                &DropdownListProps {
                    options: &FOLDERS,
                    selected: self.folder,
                    highlighted: lit,
                },
            );
            glass::paint(ctx, &menu.panel, site_is_dark())?;
            plain(ctx, &menu)?;
        }
        Ok(())
    }
}

/// Seis fotos de colores con su pie.
fn gallery(ctx: &CanvasRenderingContext2d, window: Rect, line: Color) -> Result<(), JsValue> {
    let colors = [
        (
            Color::rgba(255, 94, 98, 255),
            Color::rgba(255, 153, 102, 255),
        ),
        (
            Color::rgba(86, 204, 242, 255),
            Color::rgba(47, 128, 237, 255),
        ),
        (
            Color::rgba(247, 183, 51, 255),
            Color::rgba(252, 74, 26, 255),
        ),
        (
            Color::rgba(17, 153, 142, 255),
            Color::rgba(56, 239, 125, 255),
        ),
        (
            Color::rgba(142, 45, 226, 255),
            Color::rgba(236, 72, 153, 255),
        ),
        (Color::rgba(0, 114, 255, 255), Color::rgba(0, 198, 255, 255)),
    ];
    let width = (window.width - 24.0 * 4.0) / 3.0;
    for (index, (sky, ground)) in colors.into_iter().enumerate() {
        let x = window.x + 24.0 + (width + 24.0) * (index % 3) as f32;
        let y = window.y + 48.0 + 158.0 * (index / 3) as f32;
        let photo = Rect {
            x,
            y,
            width,
            height: 126.0,
        };
        paint_panel(ctx, &flat(photo, 12.0, sky))?;
        let below = Rect {
            y: y + 70.0,
            height: 56.0,
            ..photo
        };
        paint_panel(ctx, &flat(below, 12.0, ground))?;
        let sun = Rect {
            x: x + width * 0.62,
            y: y + 22.0,
            width: 30.0,
            height: 30.0,
        };
        paint_panel(ctx, &flat(sun, 15.0, Color::rgba(255, 255, 255, 215)))?;
        let caption = Rect {
            x: x + 4.0,
            y: y + 134.0,
            width: width * 0.6,
            height: 8.0,
        };
        paint_panel(ctx, &flat(caption, 4.0, line))?;
    }
    Ok(())
}

/// El cristal cambia de tamaño por su geometría (su desenfoque no admite
/// transformar) y lo de dentro con él.
fn card(
    ctx: &CanvasRenderingContext2d,
    parts: &SheetParts,
    motion: &SheetMotion,
    dark: bool,
) -> Result<(), JsValue> {
    let scale = motion.scale();
    let b = parts.glass.bounds;
    let (cx, top) = (b.x + b.width / 2.0, b.y + motion.offset());
    let height = motion.height();
    let mut glass = parts.glass;
    glass.bounds = Rect {
        x: cx - b.width * scale / 2.0,
        y: top,
        width: b.width * scale,
        height: height * scale,
    };
    glass.corner_radius *= scale;
    ctx.save();
    ctx.set_global_alpha(f64::from(motion.opacity()));
    let painted = paint_panel(ctx, &parts.dim)
        .and_then(|()| glass::paint(ctx, &glass, dark))
        .and_then(|()| clip_rounded(ctx, glass.bounds, glass.corner_radius))
        .and_then(|()| ctx.translate(f64::from(cx), f64::from(top)))
        .and_then(|()| ctx.scale(f64::from(scale), f64::from(scale)))
        .and_then(|()| ctx.translate(f64::from(-cx), f64::from(-b.y)))
        // Los botones siguen al borde de abajo mientras cambia el alto.
        .and_then(|()| rows(ctx, parts))
        .and_then(|()| ctx.translate(0.0, f64::from(height - b.height)))
        .and_then(|()| buttons(ctx, parts));
    ctx.restore();
    painted
}

/// Una casilla o un menú, sin el cristal que les pondría el pintor.
fn plain(ctx: &CanvasRenderingContext2d, overlay: &Overlay) -> Result<(), JsValue> {
    if let Some(highlight) = &overlay.highlight {
        paint_panel(ctx, highlight)?;
    }
    for icon in &overlay.icons {
        paint_icon(ctx, icon)?;
    }
    for text in &overlay.texts {
        paint_text(ctx, text)?;
    }
    Ok(())
}

/// La hoja de abajo: crece hacia arriba o se hunde, con los botones pegados a
/// su borde y las filas escondidas tapadas por ellos.
fn lower(
    ctx: &CanvasRenderingContext2d,
    parts: &SheetParts,
    drawer: &SheetDrawer,
    lenses: &[Lens],
    dark: bool,
) -> Result<(), JsValue> {
    let rest = parts.glass.bounds;
    let grown = drawer.height() - rest.height;
    let mut glass = parts.glass;
    glass.bounds = Rect {
        y: rest.y - grown + drawer.sunk(),
        height: drawer.height(),
        ..rest
    };
    ctx.save();
    ctx.set_global_alpha(f64::from(drawer.opacity()));
    let dimmed = paint_panel(ctx, &parts.dim);
    ctx.restore();
    dimmed?;
    glass::paint(ctx, &glass, dark)?;
    ctx.save();
    let painted = clip_rounded(ctx, glass.bounds, glass.corner_radius).and_then(|()| {
        if let Some(grabber) = parts.grabber {
            let mut handle = grabber;
            handle.bounds.y += drawer.sunk() - grown;
            paint_panel(ctx, &handle)?;
        }
        let floor = parts.buttons.first().map_or(rest.y, |(b, _)| b.bounds.y) - 8.0;
        let above = Rect {
            height: floor + drawer.sunk() - glass.bounds.y,
            ..glass.bounds
        };
        ctx.save();
        let written = clip_rounded(ctx, above, 0.0).and_then(|()| {
            ctx.translate(0.0, f64::from(drawer.sunk() - grown))?;
            rows(ctx, parts)?;
            // El tirador abierto en lente va encima.
            for ((_, [_, knob]), lens) in parts.switches.iter().zip(lenses) {
                if lens.lift() > 0.0 {
                    paint_lifted(ctx, knob, lens.lift())?;
                }
            }
            Ok(())
        });
        ctx.restore();
        written?;
        ctx.translate(0.0, f64::from(drawer.sunk()))?;
        buttons(ctx, parts)
    });
    ctx.restore();
    painted
}

fn rows(ctx: &CanvasRenderingContext2d, parts: &SheetParts) -> Result<(), JsValue> {
    for icon in &parts.icons {
        paint_icon(ctx, icon)?;
    }
    for text in &parts.texts {
        paint_text(ctx, text)?;
    }
    for field in &parts.fields {
        if let Some(ring) = &field.ring {
            paint_panel(ctx, ring)?;
        }
        paint_panel(ctx, &field.panel)?;
        ctx.save();
        let written = clip_rounded(ctx, field.clip, 0.0).and_then(|()| {
            if let Some(selection) = &field.selection {
                paint_panel(ctx, selection)?;
            }
            paint_text(ctx, &field.text)?;
            match &field.caret {
                Some(caret) => paint_panel(ctx, caret),
                None => Ok(()),
            }
        });
        ctx.restore();
        written?;
        if let Some(clear) = &field.clear {
            paint_icon(ctx, clear)?;
        }
    }
    for choice in &parts.choices {
        paint_panel(ctx, &choice.panel)?;
        plain(ctx, choice)?;
    }
    for (panel, mark, label) in &parts.marks {
        paint_panel(ctx, panel)?;
        if let Some(mark) = mark {
            paint_icon(ctx, mark)?;
        }
        paint_text(ctx, label)?;
    }
    for (_, [track, knob]) in &parts.switches {
        paint_panel(ctx, track)?;
        paint_panel(ctx, knob)?;
    }
    Ok(())
}

fn buttons(ctx: &CanvasRenderingContext2d, parts: &SheetParts) -> Result<(), JsValue> {
    for (panel, label) in &parts.buttons {
        paint_panel(ctx, panel)?;
        paint_text(ctx, label)?;
    }
    Ok(())
}

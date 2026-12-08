//! La ventana, lo que se ve detrás y la barra encima.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shadow, Shape, Text, TextAlign};
use dokka_search_field::{
    search_magnifier_at, search_panel_at, settings_search_cursor, settings_search_text,
};
use dokka_sidebar::{SidebarPlace, SidebarProps, SidebarSize, sidebar};
use dokka_theme::settings as measures;
use dokka_web_canvas::{
    clip_rounded, paint_cursor, paint_glass, paint_icon, paint_panel, paint_shadow, paint_text,
    paint_veil, paint_wallpaper,
};
use dokka_window_controls::{TrafficButtons, traffic_icons};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::data::Case;
use crate::glass;
use crate::state::{FULL, SidebarDemo};

const MARGIN: f32 = 20.0;
const TOGGLE: f32 = 30.0;
/// La línea de los semáforos: el botón y el título van centrados en ella.
const LINE: f32 = measures::TRAFFIC_TOP + measures::TRAFFIC_DIAMETER / 2.0;
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 80),
    blur: 40.0,
    offset: (0.0, 18.0),
};

fn flat(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

impl SidebarDemo {
    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        self.follow_theme();
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let width = (size.0 - MARGIN * 2.0).min(640.0);
        let window = Rect {
            x: ((size.0 - width) / 2.0).round(),
            y: MARGIN,
            width,
            height: size.1 - MARGIN * 2.0,
        };
        self.window = window;
        let frame = flat(window, measures::CORNER_RADIUS, self.theme.settings.window);
        paint_shadow(ctx, &frame, &SHADOW)?;
        ctx.save();
        let painted = clip_rounded(ctx, window, measures::CORNER_RADIUS).and_then(|()| {
            paint_panel(ctx, &frame)?;
            // Todo lo de la ventana va en sus coordenadas.
            ctx.translate(f64::from(window.x), f64::from(window.y))?;
            let local = Rect {
                x: 0.0,
                y: 0.0,
                ..window
            };
            self.content(ctx, local)?;
            self.bar(ctx, local)
        });
        ctx.restore();
        painted
    }

    /// Fotos de colores que llegan hasta debajo de la barra, como pide Apple.
    fn content(&self, ctx: &CanvasRenderingContext2d, window: Rect) -> Result<(), JsValue> {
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
        let away = self.hidden.value() / FULL;
        let left = measures::SIDEBAR_WIDTH * (1.0 - away);
        // Fija, las fotos van a su lado. Si no, la barra flota sobre ellas:
        // ocupan toda la ventana y no se mueven al esconderla.
        let (columns, side, from) = if self.fixed {
            (2, (window.width - left - 48.0) / 2.0, left + 16.0)
        } else {
            (5, (window.width - 96.0) / 5.0, 16.0)
        };
        let photos = colors.into_iter().cycle().take(columns * 4);
        for (index, (sky, ground)) in photos.enumerate() {
            let photo = Rect {
                x: from + (side + 16.0) * (index % columns) as f32,
                y: 60.0 + (side + 20.0) * (index / columns) as f32,
                width: side,
                height: side,
            };
            paint_panel(ctx, &flat(photo, 12.0, sky))?;
            let below = Rect {
                y: photo.y + side * 0.56,
                height: side * 0.44,
                ..photo
            };
            paint_panel(ctx, &flat(below, 12.0, ground))?;
        }
        let ink = self.theme.settings.row_text;
        let bar = Rect {
            height: 48.0,
            ..window
        };
        let mut back = self.theme.settings.window;
        back.alpha = 225;
        paint_panel(ctx, &flat(bar, 0.0, back))?;
        paint_text(
            ctx,
            &Text {
                // Siempre a la derecha del botón: lo acompaña al esconderse.
                x: toggle_left(away) + TOGGLE + 26.0 - 16.0 * away,
                center_y: LINE,
                content: self.label(),
                size: 15.0,
                is_bold: true,
                color: ink,
                align: TextAlign::Left,
            },
        )
    }

    fn bar(&mut self, ctx: &CanvasRenderingContext2d, window: Rect) -> Result<(), JsValue> {
        let width = measures::SIDEBAR_WIDTH;
        let large = self.case == Case::Settings;
        let rows = self.visible();
        let parts = sidebar(
            &self.theme,
            window,
            width,
            &SidebarProps {
                sections: &rows,
                selected: Some(self.selected),
                hovered: self.hovered,
                size: if large {
                    SidebarSize::Large
                } else {
                    SidebarSize::Compact
                },
                place: self.place,
                top: if large { measures::ROWS_TOP } else { 50.0 },
                scroll: self.scroll,
                empty: measures::EMPTY_TEXT,
            },
        );
        let away = self.hidden.value() / FULL;
        let slide = -(width + 4.0) * away;
        ctx.save();
        let painted = ctx
            .translate(f64::from(slide), 0.0)
            .and_then(|()| self.back(ctx, &parts.panel))
            .and_then(|()| self.rows(ctx, &parts));
        ctx.restore();
        painted?;
        self.shown = Some(parts);

        let colors = &self.theme.settings;
        let traffic = TrafficButtons::new(&self.theme);
        for icon in traffic_icons(&self.theme, &traffic, true, false) {
            paint_icon(ctx, &icon)?;
        }
        if self.fixed {
            return Ok(());
        }
        // El botón viaja desde la barra hasta quedar junto a los semáforos.
        self.toggle = Rect {
            x: toggle_left(away),
            y: LINE - TOGGLE / 2.0,
            width: TOGGLE,
            height: TOGGLE,
        };
        let ink = colors.row_text;
        let alpha = if self.over_toggle { 40 } else { 18 };
        let round = flat(self.toggle, TOGGLE / 2.0, Color { alpha, ..ink });
        paint_panel(ctx, &round)?;
        paint_icon(ctx, &toggle_icon(self.toggle, ink))
    }

    /// El fondo de la barra: cristal por capas o, fija, el de Settings Window.
    fn back(&self, ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
        if !self.fixed {
            // Al borde, la izquierda lleva la curva de la ventana.
            let corner = match self.place {
                SidebarPlace::Edge => measures::CORNER_RADIUS,
                SidebarPlace::Floating => panel.corner_radius,
            };
            glass::paint(ctx, panel, corner, self.dark)
        } else if self.dark {
            paint_veil(ctx, panel)
        } else {
            paint_glass(ctx, panel)
        }
    }

    fn rows(
        &self,
        ctx: &CanvasRenderingContext2d,
        parts: &dokka_sidebar::SidebarParts,
    ) -> Result<(), JsValue> {
        if let Some(field) = self.search() {
            let colors = &self.theme.settings;
            paint_panel(
                ctx,
                &search_panel_at(
                    colors.search_background,
                    colors.search_border,
                    field,
                    measures::SEARCH_RADIUS,
                    measures::SEARCH_BORDER_WIDTH,
                ),
            )?;
            let magnifier = search_magnifier_at(
                colors.search_icon,
                field.x + measures::SEARCH_ICON_INSET,
                field.y + (field.height - measures::SEARCH_ICON_SIDE) / 2.0,
                measures::SEARCH_ICON_SIDE,
                &Arc::new(dokka_icons::search_icon(colors.search_icon)),
            );
            paint_icon(ctx, &magnifier)?;
            paint_text(
                ctx,
                &settings_search_text(colors.search_text, field, &self.query),
            )?;
            let cursor =
                settings_search_cursor(colors.search_text, field, &self.query, self.searching);
            paint_cursor(ctx, &cursor)?;
        }
        ctx.save();
        let painted = clip_rounded(ctx, parts.clip, 0.0).and_then(|()| {
            for highlight in &parts.highlights {
                paint_panel(ctx, highlight)?;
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
        painted
    }
}

/// Dónde está el botón: de dentro de la barra (0) a junto a los semáforos (1).
fn toggle_left(away: f32) -> f32 {
    let inside = measures::SIDEBAR_WIDTH - TOGGLE - 10.0;
    inside + (96.0 - inside) * away
}

/// El icono de mostrar u ocultar la barra.
fn toggle_icon(area: Rect, color: Color) -> Icon {
    let side = 18.0;
    Icon {
        x: area.x + (area.width - side) / 2.0,
        y: area.y + (area.height - side) / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing {
            shapes: vec![Shape::Glyph {
                glyph: lucide_icons::Icon::PanelLeft.unicode(),
                x: 50.0,
                y: 50.0,
                size: 100.0,
                color,
            }],
        }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

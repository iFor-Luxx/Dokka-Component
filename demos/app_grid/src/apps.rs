//! El estilo Apps de la demo: la ventana de cristal de macOS Tahoe con título y búsqueda,
//! píldoras de categoría y las apps en cuadrícula o lista. Se pinta a tamaño real (sin pantalla
//! virtual): la ventana toma la proporción de la captura de referencia y se centra en el marco.
//! El botón ⋯ es el del Dropdown Menu compacto: se convierte en el menú con su gota.

use std::sync::Arc;

use dokka_app_grid::{
    AppsHit, AppsItem, AppsProps, AppsView, apps_hit, apps_max_scroll, apps_more_bounds,
    apps_window,
};
use dokka_demo_dropdown_menu::compact;
use dokka_dropdown_menu::{
    DropdownDrop, DropdownRow, DropdownStyle, dropdown_menu, dropdown_menu_hit, dropdown_menu_size,
};
use dokka_liquid::Glide;
use dokka_scene::{Bitmap, Color, IconImage, Rect};
use dokka_web_canvas::{
    Input, Response, clip_rounded, paint_overlay, paint_panel, paint_shadow, paint_wallpaper,
    text_width,
};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// Categorías, en el orden de las píldoras.
const CATEGORIES: [&str; 5] = [
    "Social",
    "Creatividad",
    "Productividad y finanzas",
    "Utilidades",
    "Otras",
];
/// Las que salen en la fila de sugeridas (posiciones en `super::APPS`).
const SUGGESTED: [usize; 7] = [3, 4, 7, 9, 20, 21, 26];
/// Categoría de cada app de `super::APPS`, en su mismo orden.
const CATEGORY_OF: [usize; 31] = [
    4, 2, 1, 3, 0, 4, 3, 1, 3, 2, 4, 3, 3, 1, 2, 4, 1, 4, 4, 0, 0, 4, 0, 2, 0, 4, 4, 4, 0, 0, 2,
];
/// Proporción alto/ancho de la ventana, de la captura de referencia (864×585).
const RATIO: f32 = 590.7 / 864.0;
const MAX_WIDTH: f32 = 864.0;
const MENU_ROWS: [&str; 3] = ["Por categoría", "Cuadrícula", "Lista"];
const IPHONE_SHOW: &str = "Mostrar apps del iPhone";
const IPHONE_HIDE: &str = "Ocultar apps del iPhone";
/// Posición de la fila del iPhone en el menú (tras las tres vistas y un separador).
const IPHONE_ROW: usize = 4;
/// Apps del iPhone de muestra: nombre, categoría (posición en `CATEGORIES`) y color del icono.
const IPHONE_APPS: [(&str, usize, [u8; 3]); 6] = [
    ("Brújula", 3, [58, 58, 62]),
    ("Cámara", 0, [120, 124, 132]),
    ("Cartera", 2, [30, 30, 34]),
    ("Podcasts", 0, [168, 70, 224]),
    ("Salud", 4, [255, 72, 110]),
    ("Tiempo", 3, [52, 140, 246]),
];
/// Lado del icono de muestra, en píxeles.
const PHONE_ICON: u32 = 128;
const BLINK_MS: f64 = 530.0;
/// Cuántas letras se admiten en la búsqueda.
const MAX_QUERY: usize = 24;
const SHADOW: dokka_scene::Shadow = dokka_scene::Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 44.0,
    offset: (0.0, 18.0),
};
/// El cristal de la ventana, como `presets::WINDOW`: desenfoque y colores avivados, y encima un
/// velo blanco a medias (oscuro en el tema oscuro).
const GLASS_BLUR: f64 = 20.0;
const GLASS_SATURATION: f64 = 1.5;

pub(crate) struct AppsDemo {
    category: Option<usize>,
    query: String,
    focused: bool,
    caret_visible: bool,
    last_blink: f64,
    view: AppsView,
    highlighted: Option<usize>,
    hovered_chip: Option<usize>,
    scroll: f32,
    drop: DropdownDrop,
    /// Si la ventana está abierta (se cierra con Esc o pulsando fuera).
    open: bool,
    /// 0 cerrada, 100 abierta: aparece creciendo y aclarándose, frenando.
    reveal: Glide,
    /// Si se muestran las apps del iPhone.
    iphone: bool,
    phone_icons: Vec<Arc<Bitmap>>,
    menu_hover: Option<usize>,
    last_tick: Option<f64>,
    /// Lienzo aparte, solo para medir texto fuera de `draw`.
    scratch: Option<CanvasRenderingContext2d>,
}

fn scratch_context() -> Option<CanvasRenderingContext2d> {
    let document = web_sys::window()?.document()?;
    let canvas: HtmlCanvasElement = document.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.get_context("2d").ok()??.dyn_into().ok()
}

/// El cristal de la ventana: lo de detrás desenfocado y con los colores avivados, y encima el
/// velo y el borde del panel. Lo de detrás se ve con su color, claro u oscuro.
fn paint_window_glass(
    ctx: &CanvasRenderingContext2d,
    panel: &dokka_scene::Panel,
    dark: bool,
) -> Result<(), JsValue> {
    let Some(canvas) = ctx.canvas() else {
        return Ok(());
    };
    let canvas: HtmlCanvasElement = canvas.unchecked_into();
    let b = panel.bounds;
    let transform = ctx.get_transform()?;
    let scale = transform.a();
    let (sx, sy) = (
        transform.e() + f64::from(b.x) * scale,
        transform.f() + f64::from(b.y) * scale,
    );
    let (sw, sh) = (f64::from(b.width) * scale, f64::from(b.height) * scale);
    ctx.save();
    clip_rounded(ctx, b, panel.corner_radius)?;
    ctx.set_filter(&format!(
        "blur({}px) saturate({GLASS_SATURATION})",
        GLASS_BLUR * scale
    ));
    ctx.reset_transform()?;
    ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &canvas, sx, sy, sw, sh, sx, sy, sw, sh,
    )?;
    // El velo del cristal, como el `body` de `presets::WINDOW`.
    ctx.set_filter("none");
    ctx.set_fill_style_str(if dark {
        "rgba(34, 34, 40, 0.58)"
    } else {
        "rgba(255, 255, 255, 0.5)"
    });
    ctx.fill_rect(sx, sy, sw, sh);
    ctx.restore();
    paint_panel(ctx, panel)
}

impl AppsDemo {
    pub(crate) fn new() -> Self {
        Self {
            category: None,
            query: String::new(),
            focused: true,
            caret_visible: true,
            last_blink: 0.0,
            view: AppsView::Categories,
            highlighted: None,
            hovered_chip: None,
            scroll: 0.0,
            drop: DropdownDrop::default(),
            open: true,
            reveal: Glide::at(100.0),
            iphone: false,
            phone_icons: IPHONE_APPS
                .iter()
                .map(|(_, _, color)| Arc::new(phone_icon(*color)))
                .collect(),
            menu_hover: None,
            last_tick: None,
            scratch: scratch_context(),
        }
    }

    /// Vuelve al principio al cambiar de estilo.
    pub(crate) fn reset(&mut self) {
        *self = Self::new();
    }

    fn bounds(size: (f32, f32)) -> Rect {
        let fitted = (size.0 * 0.9).min(size.1 * 0.94 / RATIO).min(MAX_WIDTH);
        let width = fitted.max(240.0);
        let height = width * RATIO;
        Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - height) / 2.0,
            width,
            height,
        }
    }

    fn items(&self, loaded: &[Option<Arc<Bitmap>>]) -> Vec<AppsItem> {
        let mut items: Vec<AppsItem> = super::APPS
            .iter()
            .enumerate()
            .map(|(index, (name, _))| AppsItem {
                name: (*name).to_owned(),
                image: loaded
                    .get(index)
                    .and_then(Option::as_ref)
                    .map(|bitmap| IconImage::Pixels(Arc::clone(bitmap))),
                category: CATEGORY_OF.get(index).copied().unwrap_or(0),
                suggested: SUGGESTED.contains(&index),
            })
            .collect();
        if self.iphone {
            for ((name, category, _), icon) in IPHONE_APPS.iter().zip(&self.phone_icons) {
                items.push(AppsItem {
                    name: (*name).to_owned(),
                    image: Some(IconImage::Pixels(Arc::clone(icon))),
                    category: *category,
                    suggested: false,
                });
            }
            // La ventana espera las apps ya ordenadas de la A a la Z.
            items.sort_by_key(|item| item.name.to_lowercase());
        }
        items
    }

    fn props<'a>(&'a self, apps: &'a [AppsItem], size: (f32, f32), dark: bool) -> AppsProps<'a> {
        AppsProps {
            apps,
            categories: &CATEGORIES,
            category: self.category,
            query: &self.query,
            caret_visible: self.focused && self.caret_visible,
            view: self.view,
            dark,
            draw_more: false,
            highlighted: self.highlighted,
            hovered_chip: self.hovered_chip,
            scroll: self.scroll,
            bounds: Self::bounds(size),
        }
    }

    fn measure(&self) -> impl Fn(&str, f32, bool) -> f32 + '_ {
        move |text, size, bold| {
            self.scratch
                .as_ref()
                .and_then(|ctx| text_width(ctx, text, size, bold).ok())
                .unwrap_or(text.chars().count() as f32 * size * 0.5)
        }
    }

    fn rows(&self) -> Vec<DropdownRow> {
        let mut rows: Vec<DropdownRow> = MENU_ROWS.map(DropdownRow::item).into();
        rows.push(DropdownRow::Separator);
        rows.push(DropdownRow::item(if self.iphone {
            IPHONE_HIDE
        } else {
            IPHONE_SHOW
        }));
        rows
    }

    /// Dónde cae el menú: el botón ⋯ se convierte en él, con su esquina superior derecha fija.
    fn menu_area(&self, trigger: Rect) -> Rect {
        let size = dropdown_menu_size(DropdownStyle::Compact, &self.rows());
        Rect {
            x: trigger.x + trigger.width - size.width,
            y: trigger.y,
            width: size.width,
            height: size.height,
        }
    }

    pub(crate) fn draw(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
        dark: bool,
        loaded: &[Option<Arc<Bitmap>>],
    ) -> Result<(), JsValue> {
        let theme = dokka_theme::light();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        if !self.open && self.reveal.value() < 0.5 {
            return paint_dock(ctx, size, dark);
        }
        let apps = self.items(loaded);
        let props = self.props(&apps, size, dark);
        let measure = self.measure();
        let parts = apps_window(&theme, &props, &measure);
        // Al abrir y cerrar la ventana crece desde casi su tamaño y se aclara (interpretación:
        // Apple no publica el movimiento).
        let shown = f64::from(self.reveal.value() / 100.0).clamp(0.0, 1.0);
        let window = Self::bounds(size);
        let (cx, cy) = (
            f64::from(window.x + window.width / 2.0),
            f64::from(window.y + window.height / 2.0),
        );
        let grow = 0.94 + 0.06 * shown;
        ctx.save();
        ctx.set_global_alpha(shown);
        ctx.translate(cx, cy)?;
        ctx.scale(grow, grow)?;
        ctx.translate(-cx, -cy)?;
        let result = self.draw_window(ctx, &theme, &props, parts, dark);
        ctx.restore();
        result?;
        if !self.open && self.reveal.value() < 99.5 {
            // Al cerrar queda el Dock debajo mientras se desvanece.
            return paint_dock(ctx, size, dark);
        }
        Ok(())
    }

    fn draw_window(
        &self,
        ctx: &CanvasRenderingContext2d,
        _theme: &dokka_theme::Theme,
        props: &AppsProps<'_>,
        parts: dokka_app_grid::AppsParts,
        dark: bool,
    ) -> Result<(), JsValue> {
        // El cristal de la ventana, y encima lo demás de la cabecera.
        let mut frame = parts.frame;
        paint_shadow(ctx, &frame.panel, &SHADOW)?;
        paint_window_glass(ctx, &frame.panel, dark)?;
        frame.panel.tint.alpha = 0;
        frame.panel.border.alpha = 0;
        frame.panel_shadow = None;
        paint_overlay(ctx, &frame)?;

        // Las apps, recortadas al contorno del contenido.
        let content = parts.content;
        ctx.save();
        if let Some(outline) = &content.content_clip {
            ctx.begin_path();
            for (index, (x, y)) in outline.iter().enumerate() {
                if index == 0 {
                    ctx.move_to(f64::from(*x), f64::from(*y));
                } else {
                    ctx.line_to(f64::from(*x), f64::from(*y));
                }
            }
            ctx.close_path();
            ctx.clip();
        }
        paint_overlay(ctx, &content)?;
        ctx.restore();

        // El botón ⋯ del Dropdown Menu compacto, que se convierte en el menú.
        let trigger = apps_more_bounds(props);
        let menu_theme = compact::theme(dark);
        // En reposo el botón son solo sus tres puntos, como en la ventana de Apple.
        let whole = || compact::face(ctx, &menu_theme, DropdownStyle::Compact, trigger);
        if !self.drop.is_visible() {
            return whole();
        }
        let rows = self.rows();
        let area = self.menu_area(trigger);
        let menu = dropdown_menu(
            &menu_theme,
            DropdownStyle::Compact,
            area,
            &rows,
            self.menu_hover,
        );
        if self.drop.is_settled() {
            return compact::glass(ctx, menu);
        }
        let frame = self.drop.frame(trigger, area);
        let face = || compact::face(ctx, &menu_theme, DropdownStyle::Compact, trigger);
        compact::paint(ctx, &frame, trigger, menu, &compact::SHADOW, whole, face)
    }

    pub(crate) fn input(
        &mut self,
        input: Input,
        size: (f32, f32),
        dark: bool,
        loaded: &[Option<Arc<Bitmap>>],
    ) -> Response {
        // Lo que hay bajo el cursor se mira antes de tocar el estado, para soltar los préstamos.
        let (hit, menu_row, max_scroll, trigger) = {
            let apps = self.items(loaded);
            let props = self.props(&apps, size, dark);
            let measure = self.measure();
            let trigger = apps_more_bounds(&props);
            let (x, y) = match &input {
                Input::Move { x, y } | Input::Down { x, y } => (*x, *y),
                _ => (-1.0, -1.0),
            };
            (
                apps_hit(&props, &measure, x, y),
                dropdown_menu_hit(
                    DropdownStyle::Compact,
                    &self.rows(),
                    self.menu_area(trigger),
                    x,
                    y,
                ),
                apps_max_scroll(&props),
                trigger,
            )
        };
        if !self.open {
            // Cerrada solo queda el icono Apps del Dock; ⌘1 y F4 también la abren.
            let opens = match &input {
                Input::Down { x, y } => inside(dock_rect(size), *x, *y),
                Input::Key { key } => matches!(key.as_str(), "F4" | "Ctrl+1" | "Meta+1"),
                _ => false,
            };
            if opens {
                self.open = true;
                self.reveal.set_target(100.0);
                self.category = None;
                self.query.clear();
                self.scroll = 0.0;
            }
            return Response {
                redraw: opens,
                pointer: matches!(&input, Input::Move { x, y } if inside(dock_rect(size), *x, *y)),
            };
        }
        let open = self.drop.is_open();
        match input {
            Input::Move { .. } => {
                if open {
                    let changed = menu_row != self.menu_hover;
                    self.menu_hover = menu_row;
                    return Response {
                        redraw: changed,
                        pointer: menu_row.is_some(),
                    };
                }
                let app = match hit {
                    Some(AppsHit::App(index)) => Some(index),
                    _ => None,
                };
                let chip = match hit {
                    Some(AppsHit::Chip(index)) => Some(index),
                    _ => None,
                };
                let changed = app != self.highlighted || chip != self.hovered_chip;
                self.highlighted = app;
                self.hovered_chip = chip;
                Response {
                    redraw: changed,
                    pointer: matches!(
                        hit,
                        Some(AppsHit::App(_) | AppsHit::Chip(_) | AppsHit::Token | AppsHit::More)
                    ),
                }
            }
            Input::Leave => {
                let changed = self.highlighted.take().is_some()
                    | self.hovered_chip.take().is_some()
                    | self.menu_hover.take().is_some();
                Response {
                    redraw: changed,
                    pointer: false,
                }
            }
            Input::Down { x, y } => {
                if open {
                    match menu_row {
                        Some(IPHONE_ROW) => {
                            self.iphone = !self.iphone;
                            self.scroll = 0.0;
                        }
                        Some(row) => {
                            self.view = match row {
                                0 => AppsView::Categories,
                                1 => AppsView::Grid,
                                _ => AppsView::List,
                            };
                            self.scroll = 0.0;
                        }
                        None => {}
                    }
                    self.drop.set(false);
                    self.menu_hover = None;
                    return Response {
                        redraw: true,
                        pointer: false,
                    };
                }
                let on_button = x >= trigger.x
                    && x < trigger.x + trigger.width
                    && y >= trigger.y
                    && y < trigger.y + trigger.height;
                if on_button {
                    self.drop.set(true);
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                if !inside(Self::bounds(size), x, y) {
                    // Pulsar fuera cierra la ventana.
                    self.close();
                    return Response {
                        redraw: true,
                        pointer: false,
                    };
                }
                match hit {
                    Some(AppsHit::Chip(index)) => {
                        self.category = Some(index);
                        self.scroll = 0.0;
                        self.hovered_chip = None;
                    }
                    Some(AppsHit::Token) => {
                        self.category = None;
                        self.scroll = 0.0;
                    }
                    Some(AppsHit::Search) => self.focused = true,
                    _ => return Response::default(),
                }
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Wheel { delta, .. } => {
                let target = (self.scroll + delta).clamp(0.0, max_scroll);
                let changed = (target - self.scroll).abs() > f32::EPSILON;
                self.scroll = target;
                Response {
                    redraw: changed,
                    pointer: false,
                }
            }
            Input::Key { key } => {
                match key.as_str() {
                    "Escape" => {
                        if open {
                            self.drop.set(false);
                        } else if !self.query.is_empty() {
                            self.query.clear();
                        } else if self.category.is_some() {
                            self.category = None;
                        } else {
                            self.close();
                        }
                    }
                    "Backspace" => {
                        if self.query.pop().is_none() {
                            self.category = None;
                        }
                    }
                    "ArrowDown" => self.scroll = (self.scroll + 60.0).clamp(0.0, max_scroll),
                    "ArrowUp" => self.scroll = (self.scroll - 60.0).clamp(0.0, max_scroll),
                    other => {
                        let mut chars = other.chars();
                        match (chars.next(), chars.next()) {
                            (Some(letter), None)
                                if !letter.is_control()
                                    && self.query.chars().count() < MAX_QUERY =>
                            {
                                self.query.push(letter);
                            }
                            _ => return Response::default(),
                        }
                    }
                }
                self.focused = true;
                self.highlighted = None;
                if !matches!(key.as_str(), "ArrowDown" | "ArrowUp") {
                    self.scroll = 0.0;
                }
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }

    pub(crate) fn tick(&mut self, now_ms: f64) -> bool {
        let seconds =
            self.last_tick
                .map_or(0.0, |last| ((now_ms - last) / 1000.0).clamp(0.0, 0.05)) as f32;
        let dropping = self.drop.tick(seconds) | self.reveal.tick(seconds);
        let visible = self.open || self.reveal.value() > 0.5;
        self.last_tick = if dropping || (self.focused && visible) {
            Some(now_ms)
        } else {
            None
        };
        if self.open && self.focused && now_ms - self.last_blink >= BLINK_MS {
            self.caret_visible = !self.caret_visible;
            self.last_blink = now_ms;
        }
        dropping || (self.open && self.focused)
    }

    fn close(&mut self) {
        self.open = false;
        self.reveal.set_target(0.0);
        self.drop.set(false);
        self.menu_hover = None;
        self.highlighted = None;
    }
}

/// Rectángulo del icono Apps del Dock (solo se ve con la ventana cerrada).
fn dock_rect(size: (f32, f32)) -> Rect {
    let side = 56.0;
    Rect {
        x: (size.0 - side) / 2.0,
        y: size.1 - side - 24.0,
        width: side,
        height: side,
    }
}

/// El Dock con el icono Apps y la ayuda para volver a abrir la ventana.
fn paint_dock(ctx: &CanvasRenderingContext2d, size: (f32, f32), dark: bool) -> Result<(), JsValue> {
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    let icon = dock_rect(size);
    let bar = Rect {
        x: icon.x - 10.0,
        y: icon.y - 10.0,
        width: icon.width + 20.0,
        height: icon.height + 20.0,
    };
    ctx.save();
    clip_rounded(ctx, bar, 26.0)?;
    ctx.set_fill_style_str(if dark {
        "rgba(40, 40, 48, 0.55)"
    } else {
        "rgba(255, 255, 255, 0.45)"
    });
    ctx.fill_rect(
        f64::from(bar.x),
        f64::from(bar.y),
        f64::from(bar.width),
        f64::from(bar.height),
    );
    ctx.restore();
    ctx.save();
    clip_rounded(ctx, icon, 14.0)?;
    ctx.set_fill_style_str("#2b7cf6");
    ctx.fill_rect(
        f64::from(icon.x),
        f64::from(icon.y),
        f64::from(icon.width),
        f64::from(icon.height),
    );
    ctx.restore();
    ctx.set_fill_style_str("#ffffff");
    ctx.set_font("600 30px system-ui, sans-serif");
    ctx.set_text_align("center");
    ctx.fill_text(
        "A",
        f64::from(icon.x + icon.width / 2.0),
        f64::from(icon.y + icon.height / 2.0 + 11.0),
    )?;
    ctx.set_font("13px system-ui, sans-serif");
    ctx.set_fill_style_str(if dark {
        "rgba(255,255,255,0.8)"
    } else {
        "rgba(0,0,0,0.65)"
    });
    ctx.fill_text(
        "Pulsa Apps, ⌘1 o F4",
        f64::from(size.0 / 2.0),
        f64::from(bar.y - 14.0),
    )
}

/// Icono de muestra de una app del iPhone: cuadrado redondeado con un degradado del color dado.
fn phone_icon(color: [u8; 3]) -> Bitmap {
    let side = PHONE_ICON as usize;
    let radius = side as f32 * 0.225;
    let mut pixels = vec![0u8; side * side * 4];
    for y in 0..side {
        for x in 0..side {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (dx, dy) = (
                (fx - side as f32 / 2.0).abs(),
                (fy - side as f32 / 2.0).abs(),
            );
            let half = side as f32 / 2.0 - radius;
            let (ox, oy) = ((dx - half).max(0.0), (dy - half).max(0.0));
            let edge = (radius - (ox * ox + oy * oy).sqrt() + 0.5).clamp(0.0, 1.0);
            let light = 1.0 + 0.22 * (1.0 - fy / side as f32);
            let at = (y * side + x) * 4;
            for (channel, value) in [color[2], color[1], color[0]].into_iter().enumerate() {
                let lit = (f32::from(value) * light).min(255.0);
                if let Some(slot) = pixels.get_mut(at + channel) {
                    *slot = (lit * edge) as u8;
                }
            }
            if let Some(slot) = pixels.get_mut(at + 3) {
                *slot = (255.0 * edge) as u8;
            }
        }
    }
    Bitmap {
        width: PHONE_ICON,
        height: PHONE_ICON,
        pixels,
    }
}

/// Si el punto cae dentro del rectángulo.
fn inside(rect: Rect, x: f32, y: f32) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

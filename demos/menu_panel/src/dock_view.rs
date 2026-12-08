//! El Dock de la demo: lo justo para abrir el menú desde su línea divisora.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dokka_dock::{DockItem, DockLayout, DockProps, dock, dock_layout};
use dokka_icons::trash_icon;
use dokka_model::DockPosition;
use dokka_scene::{Bitmap, Color, IconImage, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{load_bitmap, paint_drop, paint_scene};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// (archivo en `public/demos/iconos/`, nombre).
const APPS: [(&str, &str); 4] = [
    ("google-chrome", "Chrome"),
    ("spotify", "Spotify"),
    ("figma", "Figma"),
    ("telegram", "Telegram"),
];
/// Del Dock al borde de la demo.
const EDGE: f32 = 16.0;

pub(crate) type Images = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

pub(crate) fn load_images() -> Result<Images, JsValue> {
    let images: Images = Rc::new(RefCell::new(vec![None; APPS.len()]));
    for (index, (file, _)) in APPS.iter().enumerate() {
        let images = Rc::clone(&images);
        load_bitmap(&format!("../iconos/{file}.svg"), 128, move |bitmap| {
            if let Some(slot) = images.borrow_mut().get_mut(index) {
                *slot = Some(bitmap);
            }
        })?;
    }
    Ok(images)
}

pub(crate) fn items(theme: &Theme, images: &Images) -> Vec<DockItem> {
    let images = images.borrow();
    let mut items: Vec<DockItem> = APPS
        .iter()
        .enumerate()
        .map(|(index, (_, name))| DockItem {
            image: images
                .get(index)
                .and_then(Clone::clone)
                .map(IconImage::Pixels),
            label: (*name).to_owned(),
            running: index < 2,
            ..DockItem::default()
        })
        .collect();
    items.push(DockItem {
        image: Some(IconImage::Drawing(Arc::new(trash_icon(
            &theme.icons,
            false,
        )))),
        label: "Papelera".to_owned(),
        ..DockItem::default()
    });
    items
}

pub(crate) fn props<'a>(
    items: &'a [DockItem],
    position: DockPosition,
    cursor: Option<(f32, f32)>,
) -> DockProps<'a> {
    DockProps {
        items,
        separator_after: Some(APPS.len()),
        position,
        scale: 0.85,
        magnification: if cursor.is_some() { 1.0 } else { 0.0 },
        cursor,
    }
}

/// Dónde cae la línea del Dock de abajo, desde el centro de la demo: deja sitio
/// a la derecha para los submenús.
const DIVIDER_AT: f32 = 10.0;

/// Cuánto se corre la pantalla de abajo para poner la línea en su sitio.
fn shift(size: (f32, f32)) -> f32 {
    let items = vec![DockItem::default(); APPS.len() + 1];
    let centered = Rect {
        x: 0.0,
        y: 0.0,
        width: size.0,
        height: size.1,
    };
    let layout = dock_layout(centered, &props(&items, DockPosition::Bottom, None));
    let Some(line) = layout.separator else {
        return 0.0;
    };
    let wanted = size.0 / 2.0 + DIVIDER_AT - (line.x + line.width / 2.0);
    // En una demo estrecha el Dock no se sale por la izquierda.
    wanted.max(8.0 - layout.bar.x).min(0.0)
}

/// La pantalla, con el margen en el borde donde va el Dock.
pub(crate) fn screen(position: DockPosition, size: (f32, f32)) -> Rect {
    let (x, width, height) = match position {
        DockPosition::Left => (EDGE, size.0 - EDGE, size.1),
        DockPosition::Right => (0.0, size.0 - EDGE, size.1),
        DockPosition::Bottom => (shift(size), size.0, size.1 - EDGE),
    };
    Rect {
        x,
        y: 0.0,
        width,
        height,
    }
}

pub(crate) fn layout(position: DockPosition, size: (f32, f32), items: &[DockItem]) -> DockLayout {
    dock_layout(screen(position, size), &props(items, position, None))
}

/// El Dock como una gota de cristal.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    props: &DockProps<'_>,
    size: (f32, f32),
) -> Result<(), JsValue> {
    let layout = dock_layout(screen(props.position, size), props);
    let mut scene = dock(theme, props, &layout);
    scene.labels.clear();
    paint_drop(ctx, &scene.panel)?;
    scene.panel.tint = Color::rgba(0, 0, 0, 0);
    scene.panel.border = Color::rgba(0, 0, 0, 0);
    paint_scene(ctx, &scene)
}

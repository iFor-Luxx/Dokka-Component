//! El menú de salidas de una app: es el Dropdown Menu compacto tal cual, con
//! su botón, su cristal y su movimiento. Aquí solo se le dan las salidas.

use dokka_demo_dropdown_menu::compact;
use dokka_dropdown_menu::{
    DropdownDrop, DropdownRow, DropdownStyle, IconBuilder, dropdown_menu, dropdown_menu_hit,
    dropdown_menu_next, dropdown_menu_size,
};
use dokka_model::AudioOutput;
use dokka_scene::{Color, Drawing, Rect, Shape};
use dokka_volume_panel::{volume_output_choice, volume_output_menu_bounds, volume_output_rows};
use dokka_web_canvas::{Input, contains, site_is_dark};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Lo que hay que arrastrar desde el botón para elegir al soltar.
const DRAG: f32 = 8.0;
/// El icono de cada salida de muestra, en su orden.
const DEVICES: [IconBuilder; 3] = [speakers, headphones, monitor];

fn glyph(icon: lucide_icons::Icon, color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::Glyph {
            glyph: char::from(icon),
            x: 50.0,
            y: 50.0,
            size: 100.0,
            color,
        }],
    }
}

fn speakers(color: Color) -> Drawing {
    glyph(lucide_icons::Icon::Speaker, color)
}
fn headphones(color: Color) -> Drawing {
    glyph(lucide_icons::Icon::Headphones, color)
}
fn monitor(color: Color) -> Drawing {
    glyph(lucide_icons::Icon::Monitor, color)
}

/// El menú abierto o cerrándose.
pub(crate) struct OutputMenu {
    /// La app de cuyo botón salió.
    pub app: usize,
    pub drop: DropdownDrop,
    highlighted: Option<usize>,
    /// Por dónde va el resaltado, que se desliza.
    plate: Option<f32>,
    /// Lo que cede al pulsarlo: escala y desplazamiento.
    flex: (f32, f32, f32),
    /// Dónde se pulsó el botón, mientras no se suelte.
    held_from: Option<(f32, f32)>,
    /// Dónde se pulsó el menú, mientras no se suelte.
    pushed_from: Option<(f32, f32)>,
}

/// Dónde está el menú ahora: de qué botón sale y en qué pantalla.
pub(crate) struct Place<'a> {
    pub trigger: Rect,
    pub screen: Rect,
    pub outputs: &'a [AudioOutput],
    pub chosen: Option<usize>,
}

impl Place<'_> {
    fn rows(&self) -> Vec<DropdownRow> {
        volume_output_rows(self.outputs, &DEVICES, self.chosen)
    }

    fn area(&self, rows: &[DropdownRow]) -> Rect {
        volume_output_menu_bounds(self.trigger, rows, self.screen)
    }
}

impl OutputMenu {
    pub(crate) fn open(app: usize, from: (f32, f32)) -> Self {
        let mut drop = DropdownDrop::default();
        drop.set(true);
        Self {
            app,
            drop,
            highlighted: None,
            plate: None,
            flex: (1.0, 0.0, 0.0),
            held_from: Some(from),
            pushed_from: None,
        }
    }

    /// Se queda con la entrada mientras está abierto. Devuelve la salida
    /// elegida, si se eligió alguna.
    pub(crate) fn input(&mut self, input: &Input, place: &Place) -> Option<Option<usize>> {
        let rows = place.rows();
        let area = place.area(&rows);
        let row = |x, y| dropdown_menu_hit(DropdownStyle::Compact, &rows, area, x, y);
        let mut picked = None;
        match input {
            Input::Move { x, y } => {
                if let Some((from_x, from_y)) = self.pushed_from {
                    self.flex.1 = compact::resistance(x - from_x);
                    self.flex.2 = compact::resistance(y - from_y);
                }
                self.highlighted = row(*x, *y);
            }
            Input::Down { x, y } => {
                if contains(&area, *x, *y) {
                    // Se elige al soltar.
                    self.highlighted = row(*x, *y);
                    self.pushed_from = Some((*x, *y));
                } else {
                    self.drop.set(false);
                }
            }
            Input::Up { x, y } => {
                // Desde el botón, solo cuenta si se arrastró hasta la opción.
                let click_on_button = self
                    .held_from
                    .take()
                    .is_some_and(|(from_x, from_y)| (x - from_x).hypot(y - from_y) <= DRAG);
                self.pushed_from = None;
                if !click_on_button {
                    picked = row(*x, *y);
                }
            }
            Input::Key { key } => match key.as_str() {
                "ArrowDown" | "ArrowUp" => {
                    let down = key == "ArrowDown";
                    self.highlighted = dropdown_menu_next(&rows, self.highlighted, down);
                }
                "Enter" => picked = self.highlighted,
                "Escape" => self.drop.set(false),
                _ => {}
            },
            Input::Leave => (self.held_from, self.pushed_from) = (None, None),
            Input::Wheel { .. } => {}
        }
        let choice = picked.and_then(volume_output_choice);
        if choice.is_some() {
            self.drop.set(false);
        }
        choice
    }

    pub(crate) fn hovering(&self) -> bool {
        self.highlighted.is_some()
    }

    /// Avanza la gota, el resaltado y la flexión; `true` si hay que repintar.
    pub(crate) fn tick(&mut self, seconds: f32, outputs: &[AudioOutput]) -> bool {
        let top = self.highlighted.and_then(|index| {
            let rows = volume_output_rows(outputs, &DEVICES, None);
            let size = dropdown_menu_size(DropdownStyle::Compact, &rows);
            let area = Rect {
                x: 0.0,
                y: 0.0,
                width: size.width,
                height: size.height,
            };
            let theme = compact::theme(false);
            let menu = dropdown_menu(&theme, DropdownStyle::Compact, area, &rows, Some(index));
            menu.highlight.map(|row| row.bounds.y)
        });
        let dropping = self.drop.tick(seconds);
        let gliding = compact::glide_plate(&mut self.plate, top, seconds);
        let flexing = compact::settle_flex(&mut self.flex, self.pushed_from.is_some(), seconds);
        dropping || gliding || flexing
    }

    /// `true` si el menú abierto cubre ese punto.
    pub(crate) fn covers(&self, place: &Place, x: f32, y: f32) -> bool {
        self.drop.is_open() && contains(&place.area(&place.rows()), x, y)
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        place: &Place,
    ) -> Result<(), JsValue> {
        let theme = compact::theme(site_is_dark());
        let rows = place.rows();
        let area = place.area(&rows);
        let mut menu = dropdown_menu(
            &theme,
            DropdownStyle::Compact,
            area,
            &rows,
            self.highlighted,
        );
        if !self.drop.is_settled() {
            let frame = self.drop.frame(place.trigger, area);
            let whole = || button(ctx, place.trigger, false);
            let face = || compact::face(ctx, &theme, DropdownStyle::Compact, place.trigger);
            return compact::paint(
                ctx,
                &frame,
                place.trigger,
                menu,
                &compact::SHADOW,
                whole,
                face,
            );
        }
        if let (Some(plate), Some(y)) = (menu.highlight.as_mut(), self.plate) {
            plate.bounds.y = area.y + y;
        }
        ctx.save();
        let painted =
            compact::flex(ctx, place.trigger, self.flex).and_then(|()| compact::glass(ctx, menu));
        ctx.restore();
        painted
    }
}

/// El botón del Dropdown Menu compacto.
pub(crate) fn button(
    ctx: &CanvasRenderingContext2d,
    trigger: Rect,
    hovered: bool,
) -> Result<(), JsValue> {
    let theme = compact::theme(site_is_dark());
    compact::button(ctx, &theme, DropdownStyle::Compact, trigger, hovered)
}

//! El estado del mezclador en la demo: qué está abierto y su movimiento, y
//! cómo se pintan sus filas recortadas a lo que ya ha asomado.

use dokka_dropdown_menu::{DropdownStyle, dropdown_menu_size};
use dokka_liquid::Glide;
use dokka_model::AudioOutput;
use dokka_scene::Rect;
use dokka_volume_panel::{
    AppVolume, VolumeMixer, VolumeMixerParts, volume_output_button, volume_output_rows,
    volume_panel_size,
};
use dokka_web_canvas::{clip_rounded, paint_icon, paint_panel, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::apps::{Logos, sample};
use crate::menu::{self, OutputMenu, Place};

/// `Glide` se para a 0,3 de su destino: se anima de 0 a 100, no de 0 a 1.
const FULL: f32 = 100.0;

pub(crate) struct Mixing {
    /// El estilo "Con mezclador"; sin él el panel es el sencillo.
    enabled: bool,
    apps: Vec<AppVolume>,
    logos: Logos,
    open: bool,
    opening: Glide,
    /// El menú de salidas, abierto o cerrándose.
    pub(crate) menu: Option<OutputMenu>,
}

impl Mixing {
    pub(crate) fn new() -> Result<Self, JsValue> {
        Ok(Self {
            enabled: true,
            apps: sample(),
            logos: Logos::load()?,
            open: false,
            opening: Glide::at(0.0),
            menu: None,
        })
    }

    /// Lo que pide el componente; `None` en el estilo sencillo.
    pub(crate) fn mixer(&self, held: Option<usize>) -> Option<VolumeMixer<'_>> {
        self.enabled.then(|| VolumeMixer {
            apps: &self.apps,
            open: self.opening.value() / FULL,
            held,
        })
    }

    /// El alto del panel con todo lo que ahora puede abrirse, para pedir sitio
    /// de una vez y no mover la página en cada fotograma.
    /// Cuenta el menú de la última app, que cuelga por debajo del panel.
    pub(crate) fn tallest(&self, outputs: &[AudioOutput]) -> Option<f32> {
        let shown = self.open || self.opening.value() > 0.0;
        let mixer = VolumeMixer {
            apps: &self.apps,
            open: if shown { 1.0 } else { 0.0 },
            held: None,
        };
        if !self.enabled {
            return None;
        }
        let panel = volume_panel_size(outputs, Some(&mixer));
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: panel.width,
            height: panel.height,
        };
        let last = shown.then(|| self.apps.len().checked_sub(1)).flatten();
        let menu = last
            .and_then(|index| volume_output_button(bounds, index, outputs, &mixer))
            .map_or(0.0, |button| {
                let rows = volume_output_rows(outputs, &[], None);
                button.y + dropdown_menu_size(DropdownStyle::Compact, &rows).height
            });
        Some(panel.height.max(menu))
    }

    pub(crate) fn enable(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub(crate) fn toggle(&mut self) {
        self.open = !self.open;
        self.opening.set_target(if self.open { FULL } else { 0.0 });
        if !self.open {
            self.menu = None;
        }
    }

    pub(crate) fn mute(&mut self, index: usize) {
        if let Some(app) = self.apps.get_mut(index) {
            app.is_muted = !app.is_muted;
        }
    }

    /// Mover la barra de una app le quita el silencio.
    pub(crate) fn set_level(&mut self, index: usize, level: f32) {
        if let Some(app) = self.apps.get_mut(index) {
            app.level = level;
            app.is_muted = false;
        }
    }

    pub(crate) fn pick(&mut self, index: usize, from: (f32, f32)) {
        self.menu = Some(OutputMenu::open(index, from));
    }

    pub(crate) fn choose(&mut self, index: usize, output: Option<usize>) {
        if let Some(app) = self.apps.get_mut(index) {
            app.output = output;
        }
    }

    /// El botón del menú de cada app sobre el panel de `bounds`.
    pub(crate) fn buttons(&self, bounds: Rect, outputs: &[AudioOutput]) -> Vec<Rect> {
        let Some(mixer) = self.mixer(None) else {
            return Vec::new();
        };
        (0..self.apps.len())
            .filter_map(|index| volume_output_button(bounds, index, outputs, &mixer))
            .collect()
    }

    /// El menú y de qué botón sale, dentro de `screen`.
    pub(crate) fn placed<'a>(
        &self,
        bounds: Rect,
        screen: Rect,
        outputs: &'a [AudioOutput],
    ) -> Option<Place<'a>> {
        let app = self.menu.as_ref()?.app;
        Some(Place {
            trigger: *self.buttons(bounds, outputs).get(app)?,
            screen,
            outputs,
            chosen: self.apps.get(app)?.output,
        })
    }

    /// Avanza; `true` si hay que repintar.
    pub(crate) fn tick(&mut self, seconds: f32, outputs: &[AudioOutput]) -> bool {
        let arrived = self.logos.fill(&mut self.apps);
        let opening = self.opening.value();
        self.opening.tick(seconds);
        let dropping = match &mut self.menu {
            Some(menu) => {
                let moving = menu.tick(seconds, outputs);
                if !menu.drop.is_visible() {
                    self.menu = None;
                }
                moving
            }
            None => false,
        };
        arrived || dropping || opening != self.opening.value()
    }
}

/// Las filas de las apps y sus botones, recortados a la zona que ya ha asomado.
/// El botón de `taken` no se pinta: ahora es su menú.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    parts: &VolumeMixerParts,
    buttons: &[Rect],
    taken: Option<usize>,
    hovered: Option<usize>,
) -> Result<(), JsValue> {
    if parts.area.height <= 0.0 {
        return Ok(());
    }
    ctx.save();
    let painted = clip_rounded(ctx, parts.area, 0.0).and_then(|()| {
        for panel in parts.sliders.iter().flatten() {
            paint_panel(ctx, panel)?;
        }
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        for icon in &parts.icons {
            paint_icon(ctx, icon)?;
        }
        for (index, button) in buttons.iter().enumerate() {
            if taken != Some(index) {
                menu::button(ctx, *button, hovered == Some(index))?;
            }
        }
        Ok(())
    });
    ctx.restore();
    painted
}

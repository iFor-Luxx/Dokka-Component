//! Cómo se pinta el panel mientras brota, cambia o se recoge. El cristal es
//! caro: al empezar se le hace una foto y lo que se mueve es la foto.

use dokka_menubar::MenubarHit;
use dokka_scene::{Color, Panel, Rect, Shadow};
use dokka_web_canvas::{clip_rounded, paint_frost, paint_shadow, set_embedded};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::MenubarDemo;
use crate::layer::Layer;
use crate::panels::SEARCH;

const RADIUS: f32 = 22.0;
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 30.0,
    offset: (0.0, 12.0),
};
const CLEAR: Color = Color::rgba(0, 0, 0, 0);
/// Desenfoque de la foto borrosa, la que se ve al brotar.
const SOFT: f32 = 7.0;

/// Cuánto sobresale la sombra alrededor de una tarjeta.
const SPREAD: f32 = 44.0;

/// La foto de un panel en reposo, nítida y borrosa, y su sombra suelta. Los
/// lienzos se reutilizan de una animación a otra.
pub(crate) struct Shot {
    sharp: Layer,
    soft: Layer,
    shadow: Layer,
    hit: MenubarHit,
    area: Rect,
}

impl MenubarDemo {
    /// Pinta el panel de `hit` en su sitio.
    fn embedded(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
        hit: MenubarHit,
    ) -> Result<(), JsValue> {
        let Some(((dx, dy), _)) = self.place(hit, size) else {
            return Ok(());
        };
        let Some(panel) = self.panels.get_mut(hit) else {
            return Ok(());
        };
        ctx.save();
        panel.placed((dx, dy));
        set_embedded(true);
        let painted = ctx
            .translate(dx.into(), dy.into())
            .and_then(|()| panel.draw(ctx, size));
        set_embedded(false);
        ctx.restore();
        painted
    }

    fn shoot(
        &mut self,
        size: (f32, f32),
        hit: MenubarHit,
        old: Option<Shot>,
    ) -> Result<Option<Shot>, JsValue> {
        let Some((_, mut area)) = self.place(hit, size) else {
            return Ok(None);
        };
        area.height = area.height.min(size.1 - area.y);
        let mut shot = match old {
            Some(shot) => shot,
            None => Shot {
                sharp: Layer::new()?,
                soft: Layer::new()?,
                shadow: Layer::new()?,
                hit,
                area,
            },
        };
        (shot.hit, shot.area) = (hit, area);
        shot.sharp.resize(size)?;
        // Solo el trozo del panel: copiar toda la pantalla es lo más caro.
        self.backdrop.blit_part(&shot.sharp.ctx, area, area)?;
        self.embedded(&shot.sharp.ctx, size, hit)?;
        shot.soft.resize(size)?;
        shot.sharp.blit_part(&shot.soft.ctx, area, area)?;
        paint_frost(&shot.soft.ctx, &flat(area, 0.0), SOFT)?;
        shot.shadow.resize(size)?;
        shot.shadow.wipe();
        paint_shadow(&shot.shadow.ctx, &flat(area, RADIUS), &SHADOW)?;
        Ok(Some(shot))
    }

    /// Las fotos que hacen falta para la animación en curso.
    fn prepare(&mut self, size: (f32, f32)) -> Result<(), JsValue> {
        if !self.stale {
            return Ok(());
        }
        self.stale = false;
        let wanted = [self.motion.panel(), self.motion.previous()];
        let mut old = std::mem::take(&mut self.shots);
        let mut shots = Vec::new();
        for hit in wanted.into_iter().flatten() {
            let reused = old.pop();
            shots.extend(self.shoot(size, hit, reused)?);
        }
        self.shots = shots;
        Ok(())
    }

    pub(crate) fn paint_panel_motion(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let Some(hit) = self.motion.panel() else {
            return Ok(());
        };
        let previous = self.motion.previous();
        let opening = self.motion.opening();
        if previous.is_none() && opening >= 0.995 {
            return self.embedded(ctx, size, hit);
        }
        if !self.is_card(hit) {
            return self.paint_loose(ctx, size, hit);
        }
        self.prepare(size)?;
        let find = |hit| self.shots.iter().find(|shot| shot.hit == hit);
        let Some(shot) = find(hit) else {
            return Ok(());
        };
        // El mismo cristal pasando de un panel a otro.
        if let Some(old) = previous.and_then(find) {
            let to = self.motion.bounds();
            let mix = self.motion.mix();
            return framed(ctx, shot, to, 1.0, || {
                // El que se va queda borroso: dos textos nítidos se montarían.
                old.soft.blit_part(ctx, old.area, to)?;
                ctx.set_global_alpha(mix.into());
                shot.soft.blit_part(ctx, shot.area, to)?;
                ctx.set_global_alpha((mix * mix * mix).into());
                shot.sharp.blit_part(ctx, shot.area, to)
            });
        }
        // Brota de su icono.
        let area = shot.area;
        let center = self
            .icon_center(hit, size.0)
            .unwrap_or(area.x + area.width / 2.0);
        let origin = (center, area.y - 8.0);
        let scale = self.motion.scale();
        let to = Rect {
            x: origin.0 + (area.x - origin.0) * scale,
            y: origin.1 + (area.y - origin.1) * scale,
            width: area.width * scale,
            height: area.height * scale,
        };
        framed(ctx, shot, to, opening, || {
            shot.soft.blit_part(ctx, area, to)?;
            // Se aclara a medida que crece.
            ctx.set_global_alpha((opening * opening * opening).into());
            shot.sharp.blit_part(ctx, area, to)
        })
    }
}

impl MenubarDemo {
    /// Spotlight y el Centro de control son piezas sueltas: una foto traería el
    /// fondo de entre ellas. Se pintan tal cual, creciendo y apareciendo.
    fn paint_loose(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
        hit: MenubarHit,
    ) -> Result<(), JsValue> {
        let area = self.motion.bounds();
        // El Centro de control brota de su icono; Spotlight, de su centro.
        let origin = if hit == SEARCH {
            (size.0 / 2.0, area.y + 26.0)
        } else {
            let center = self
                .icon_center(hit, size.0)
                .unwrap_or(area.x + area.width / 2.0);
            (center, area.y - 8.0)
        };
        let scale = f64::from(self.motion.scale());
        ctx.save();
        ctx.set_global_alpha(self.motion.opening().into());
        let painted = ctx
            .translate(origin.0.into(), origin.1.into())
            .and_then(|()| ctx.scale(scale, scale))
            .and_then(|()| ctx.translate((-origin.0).into(), (-origin.1).into()))
            .and_then(|()| self.embedded(ctx, size, hit));
        ctx.restore();
        painted
    }
}

fn flat(bounds: Rect, corner_radius: f32) -> Panel {
    Panel {
        bounds,
        corner_radius,
        border_width: 0.0,
        tint: CLEAR,
        border: CLEAR,
    }
}

/// Pinta `inside` recortado a `to`, con la sombra de `shot`.
fn framed(
    ctx: &CanvasRenderingContext2d,
    shot: &Shot,
    to: Rect,
    alpha: f32,
    inside: impl FnOnce() -> Result<(), JsValue>,
) -> Result<(), JsValue> {
    ctx.save();
    ctx.set_global_alpha(alpha.into());
    // La sombra, estirada igual que la tarjeta.
    let area = shot.area;
    let (sx, sy) = (to.width / area.width, to.height / area.height);
    let from = Rect {
        x: area.x - SPREAD,
        y: area.y - SPREAD,
        width: area.width + SPREAD * 2.0,
        height: area.height + SPREAD * 2.0,
    };
    let around = Rect {
        x: to.x - SPREAD * sx,
        y: to.y - SPREAD * sy,
        width: from.width * sx,
        height: from.height * sy,
    };
    let shaded = shot.shadow.blit_part(ctx, from, around);
    let painted = shaded
        .and_then(|()| clip_rounded(ctx, to, RADIUS))
        .and_then(|()| inside());
    ctx.restore();
    painted
}

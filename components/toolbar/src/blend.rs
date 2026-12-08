//! A medio abrir el buscador, la barra va de un reparto al otro: los grupos se
//! desplazan y los que dejan de caber se encogen hasta fundirse en ».

use dokka_scene::Rect;

use crate::{ToolbarLayout, ToolbarParts, ToolbarPiece};

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn between(from: Rect, to: Rect, t: f32) -> Rect {
    Rect {
        x: lerp(from.x, to.x, t),
        y: lerp(from.y, to.y, t),
        width: lerp(from.width, to.width, t),
        height: lerp(from.height, to.height, t),
    }
}

/// Lleva el cristal a `to` y reparte lo de dentro; los dibujos quedan a `size`
/// de su tamaño.
fn fit(piece: &mut ToolbarPiece, to: Rect, size: f32) {
    let from = piece.glass.bounds;
    if from.width <= 0.0 || from.height <= 0.0 {
        return;
    }
    let (sx, sy) = (to.width / from.width, to.height / from.height);
    let place = |x: f32, y: f32| (to.x + (x - from.x) * sx, to.y + (y - from.y) * sy);
    piece.glass.bounds = to;
    piece.glass.corner_radius = to.height / 2.0;
    for plate in &mut piece.plates {
        let (x, y) = place(plate.bounds.x, plate.bounds.y);
        plate.bounds = Rect {
            x,
            y,
            width: plate.bounds.width * sx,
            height: plate.bounds.height * sy,
        };
    }
    for icon in &mut piece.icons {
        let half = icon.side / 2.0;
        let (x, y) = place(icon.x + half, icon.y + half);
        icon.side *= size;
        icon.x = x - icon.side / 2.0;
        icon.y = y - icon.side / 2.0;
    }
    for text in &mut piece.texts {
        (text.x, text.center_y) = place(text.x, text.center_y);
    }
}

/// El » de unas piezas: la que no es un grupo ni el buscador.
fn overflow(parts: &ToolbarParts, layout: &ToolbarLayout) -> Option<ToolbarPiece> {
    parts
        .pieces
        .iter()
        .find(|piece| piece.group.is_none() && layout.search != Some(piece.glass.bounds))
        .cloned()
}

/// Entre la barra con el buscador cerrado (`from`) y abierto (`to`), a `t`.
/// Los grupos y » salen de ahí; el buscador y el título, de `now`.
pub(crate) fn blend(
    now: ToolbarParts,
    now_layout: &ToolbarLayout,
    (from, from_layout): (ToolbarParts, &ToolbarLayout),
    (to, to_layout): (ToolbarParts, &ToolbarLayout),
    t: f32,
) -> ToolbarParts {
    let more_before = overflow(&from, from_layout);
    let more_after = overflow(&to, to_layout);
    let mut merging = Vec::new();
    let mut staying = Vec::new();
    for mut piece in from.pieces {
        let Some(group) = piece.group else {
            continue;
        };
        let rest = piece.glass.bounds;
        if let Some(end) = to.pieces.iter().find(|p| p.group == Some(group)) {
            fit(&mut piece, between(rest, end.glass.bounds, t), 1.0);
            staying.push(piece);
        } else if let Some(end) = &more_after {
            fit(
                &mut piece,
                between(rest, end.glass.bounds, t),
                1.0 - 0.5 * t,
            );
            piece.content = (1.0 - t / 0.85).max(0.0);
            piece.opacity = ((1.0 - t) / 0.15).min(1.0);
            merging.push(piece);
        }
    }
    if let Some(mut more) = more_after {
        match more_before {
            Some(start) => {
                let end = more.glass.bounds;
                fit(&mut more, between(start.glass.bounds, end, t), 1.0);
            }
            None => {
                more.content = ((t - 0.75) / 0.25).clamp(0.0, 1.0);
                // Sale cuando el grupo ya ha llegado encima.
                more.opacity = ((t - 0.7) / 0.25).clamp(0.0, 1.0);
            }
        }
        merging.push(more);
    }
    let search = now
        .pieces
        .into_iter()
        .filter(|p| p.group.is_none() && now_layout.search == Some(p.glass.bounds));
    merging.extend(staying);
    merging.extend(search);
    ToolbarParts {
        pieces: merging,
        ..now
    }
}

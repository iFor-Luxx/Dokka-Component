//! El control de páginas de Apple: los puntos dentro de una cápsula. Se ven
//! diez como mucho, todos a la misma distancia, y, si hay más páginas por un lado, los dos de esa punta se
//! encogen. Medido de la imagen de su guía ("Page controls").
//!
//! `first` es la página que queda en el extremo izquierdo; puede llevar
//! decimales mientras la fila se desliza.

use dokka_scene::{Dot, Rect};
use dokka_theme::{Theme, launchpad as measures};

use super::PageDotsProps;

/// Puntos que se ven a la vez.
const VISIBLE: usize = 10;
/// Paso entre dos puntos y alto de la cápsula, en diámetros de punto.
const PITCH: f32 = 2.22;
const HEIGHT: f32 = 3.0;
/// Ancho de la cápsula cuando no caben todos.
const FULL_WIDTH: f32 = 23.125;

/// Primera página visible tras ir a `current`: la fila solo se mueve cuando el
/// punto actual llegaría a una de las puntas encogidas.
pub fn window_first(first: usize, current: usize, total: usize) -> usize {
    if total <= VISIBLE {
        return 0;
    }
    let most = total - VISIBLE;
    let first = first.min(most);
    let low = if first > 0 { first + 2 } else { 0 };
    let high = first + VISIBLE - 1 - if first < most { 2 } else { 0 };
    if current < low {
        current.saturating_sub(2)
    } else if current > high {
        (current + 3).saturating_sub(VISIBLE).min(most)
    } else {
        first
    }
}

/// Tamaño de un punto según su sitio contado desde una punta: 0 fuera de la
/// fila, la mitad en el extremo, tres cuartos el siguiente y entero el resto.
fn edge_size(slot: f32) -> f32 {
    if slot < 0.0 {
        0.5 * (slot + 1.0).max(0.0)
    } else {
        (0.5 + 0.25 * slot).min(1.0)
    }
}

/// Centro horizontal y tamaño (de 0 a 1) de cada página.
pub(crate) fn places(props: &PageDotsProps, first: f32) -> Vec<(f32, f32)> {
    let total = props.total.max(1);
    let shown = total.min(VISIBLE);
    let diameter = measures::dot_diameter(props.screen.width);
    // Cuánto se encoge cada punta: solo si quedan páginas por ese lado.
    let before = first.clamp(0.0, 1.0);
    let after = ((total - shown) as f32 - first).clamp(0.0, 1.0);

    let mut places: Vec<(f32, f32)> = (0..total)
        .map(|index| {
            let slot = index as f32 - first;
            let left = 1.0 - before * (1.0 - edge_size(slot));
            let right = 1.0 - after * (1.0 - edge_size((shown - 1) as f32 - slot));
            (index as f32 * diameter * PITCH, left * right)
        })
        .collect();
    // Lo que se ve queda centrado en la pantalla.
    let middle = (along(&places, first) + along(&places, first + (shown - 1) as f32)) / 2.0;
    let shift = props.screen.width / 2.0 - middle;
    places.iter_mut().for_each(|place| place.0 += shift);
    places
}

/// Centro horizontal de un punto intermedio entre dos páginas.
pub(crate) fn along(places: &[(f32, f32)], page: f32) -> f32 {
    let last = places.len().saturating_sub(1);
    let page = page.clamp(0.0, last as f32);
    let low = page.floor() as usize;
    let x = |index: usize| places.get(index.min(last)).map_or(0.0, |place| place.0);
    x(low) + (x(low + 1) - x(low)) * (page - low as f32)
}

/// Paso entre dos puntos grandes.
pub(crate) fn pitch(props: &PageDotsProps) -> f32 {
    measures::dot_diameter(props.screen.width) * PITCH
}

/// Puntos del control; hay uno por página, los de fuera con diámetro cero.
pub fn control_dots(theme: &Theme, props: &PageDotsProps, first: f32) -> Vec<Dot> {
    let full = measures::dot_diameter(props.screen.width);
    let middle = measures::dots_center_y(props.screen.height);
    let current = props.current.min(props.total.max(1) - 1);
    places(props, first)
        .into_iter()
        .enumerate()
        .map(|(index, (x, size))| {
            let diameter = full * size;
            Dot {
                x: x - diameter / 2.0,
                y: middle - diameter / 2.0,
                diameter,
                color: if index == current {
                    theme.launchpad.dot_active
                } else {
                    theme.launchpad.dot_inactive
                },
            }
        })
        .collect()
}

/// Zona de la cápsula. No cambia de tamaño al deslizarse la fila.
pub fn control_capsule(props: &PageDotsProps) -> Rect {
    let diameter = measures::dot_diameter(props.screen.width);
    let total = props.total.max(1);
    let width = if total <= VISIBLE {
        // El primero y el último, en el centro de los extremos redondos.
        diameter * ((total - 1) as f32 * PITCH + HEIGHT)
    } else {
        diameter * FULL_WIDTH
    };
    let height = diameter * HEIGHT;
    Rect {
        x: (props.screen.width - width) / 2.0,
        y: measures::dots_center_y(props.screen.height) - height / 2.0,
        width,
        height,
    }
}

/// Página que toca al pulsar o arrastrar por la cápsula: la del punto visible
/// más cercano.
pub fn control_page(props: &PageDotsProps, first: f32, x: f32) -> usize {
    places(props, first)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, size))| *size > 0.25)
        .min_by(|(_, a), (_, b)| (a.0 - x).abs().total_cmp(&(b.0 - x).abs()))
        .map_or(0, |(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dokka_scene::Size;

    fn props(total: usize) -> PageDotsProps {
        PageDotsProps {
            screen: Size {
                width: 2560.0,
                height: 1440.0,
            },
            total,
            current: 0,
        }
    }

    #[test]
    fn only_the_ends_with_more_pages_shrink() {
        let sizes = |first: f32| -> Vec<f32> {
            places(&props(14), first)
                .iter()
                .map(|place| place.1)
                .filter(|size| *size > 0.0)
                .collect()
        };
        assert_eq!(
            sizes(0.0),
            [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.75, 0.5]
        );
        assert_eq!(
            sizes(1.0),
            [0.5, 0.75, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.75, 0.5]
        );
        assert!(places(&props(5), 0.0).iter().all(|place| place.1 == 1.0));
    }

    #[test]
    fn the_row_moves_before_the_current_dot_shrinks() {
        assert_eq!(window_first(0, 7, 14), 0);
        assert_eq!(window_first(0, 8, 14), 1);
        assert_eq!(window_first(0, 13, 14), 4);
        assert_eq!(window_first(4, 5, 14), 3);
        assert_eq!(window_first(4, 0, 14), 0);
    }

    #[test]
    fn pressing_picks_the_nearest_visible_dot() {
        let props = props(14);
        let capsule = control_capsule(&props);
        assert_eq!(control_page(&props, 0.0, capsule.x - 500.0), 0);
        assert_eq!(control_page(&props, 0.0, capsule.x + 900.0), 9);
    }
}

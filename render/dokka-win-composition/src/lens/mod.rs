//! La lente del cristal. El compositor de Windows no deja deformar lo de detrás, así que cada
//! pieza de cristal se pinta aparte: se copia el monitor, se curva con un sombreador y se entrega
//! al compositor como fondo de la pieza. Si algo falla, queda el desenfoque del sistema.
//!
//! Para no verse a sí misma, la ventana con cristal se excluye de las capturas: no sale en
//! recortes ni al compartir pantalla. `DOKKA_LENS=0` apaga la lente.

mod desktop;
mod engine;
mod place;
mod state;

use std::cell::RefCell;

use windows::System::{DispatcherQueue, DispatcherQueueTimer};
use windows::UI::Composition::{Compositor, ContainerVisual, RectangleClip, SpriteVisual};
use windows::Win32::Foundation::HWND;
use windows::core::{IInspectable, Result};

use state::State;

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static TIMER: RefCell<Option<DispatcherQueueTimer>> = const { RefCell::new(None) };
}

/// Lo que la lente necesita saber del material de una pieza.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Material {
    /// Desenfoque, en píxeles lógicos.
    pub(crate) blur: f32,
    pub(crate) saturation: f32,
    pub(crate) dark: bool,
}

/// Quita la pieza de la lente al desaparecer su capa.
pub(crate) struct LensHandle(u64);

impl Drop for LensHandle {
    fn drop(&mut self) {
        // Al cerrar el hilo el estado puede haber desaparecido ya.
        let _ = STATE.try_with(|state| {
            if let Ok(mut state) = state.try_borrow_mut() {
                state.remove(self.0);
            }
        });
    }
}

/// Apunta la raíz visual de una ventana, para saber dónde está cada pieza.
pub(crate) fn register_root(root: &ContainerVisual, window: HWND) {
    STATE.with_borrow_mut(|state| state.roots.push((root.clone(), window)));
}

/// Pone la lente en `visual` y arranca el reloj que la repinta.
pub(crate) fn attach(
    compositor: &Compositor,
    visual: &SpriteVisual,
    clip: &RectangleClip,
    material: Material,
) -> Result<Option<LensHandle>> {
    if std::env::var("DOKKA_LENS").is_ok_and(|value| value == "0") {
        return Ok(None);
    }
    start_timer()?;
    let id = STATE.with_borrow_mut(|state| state.add(compositor, visual, clip, material));
    Ok(Some(LensHandle(id)))
}

fn start_timer() -> Result<()> {
    TIMER.with_borrow_mut(|timer| {
        if timer.is_some() {
            return Ok(());
        }
        let new = DispatcherQueue::GetForCurrentThread()?.CreateTimer()?;
        new.SetInterval(std::time::Duration::from_millis(8).into())?;
        new.Tick(&windows::Foundation::TypedEventHandler::<
            DispatcherQueueTimer,
            IInspectable,
        >::new(|_, _| {
            STATE.with(|state| {
                if let Ok(mut state) = state.try_borrow_mut() {
                    state.tick();
                }
            });
            Ok(())
        }))?;
        new.Start()?;
        *timer = Some(new);
        Ok(())
    })
}

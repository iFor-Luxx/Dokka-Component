//! Las piezas con lente y su repintado.

use std::error::Error;

use windows::UI::Composition::{
    CompositionStretch, Compositor, ContainerVisual, RectangleClip, SpriteVisual,
};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows::Win32::System::WinRT::Composition::ICompositorInterop;
use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE};
use windows::core::Interface;

use super::Material;
use super::desktop::Desktop;
use super::engine::{Engine, Piece, Target};
use super::place::{Place, place};

struct Entry {
    id: u64,
    compositor: Compositor,
    visual: SpriteVisual,
    /// De él sale el radio, que cambia al moverse una gota o desplegarse un panel.
    clip: RectangleClip,
    material: Material,
    swap: Option<(IDXGISwapChain1, (u32, u32))>,
    scratch: Option<[Target; 2]>,
    /// Sitio y radio del último pintado.
    drawn: Option<(Place, f32)>,
    /// Lo que había detrás la última vez.
    behind: Vec<u8>,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) roots: Vec<(ContainerVisual, HWND)>,
    entries: Vec<Entry>,
    engine: Option<Engine>,
    desktops: Vec<Desktop>,
    excluded: Vec<HWND>,
    /// Fotogramas que se esperan tras excluir una ventana, para que la copia ya no la traiga.
    settle: u8,
    next: u64,
    /// La tarjeta o el escritorio no dejan copiar la pantalla: queda el desenfoque del sistema.
    failed: bool,
}

impl State {
    pub(super) fn add(
        &mut self,
        compositor: &Compositor,
        visual: &SpriteVisual,
        clip: &RectangleClip,
        material: Material,
    ) -> u64 {
        self.next += 1;
        self.entries.push(Entry {
            id: self.next,
            compositor: compositor.clone(),
            visual: visual.clone(),
            clip: clip.clone(),
            material,
            swap: None,
            scratch: None,
            drawn: None,
            behind: Vec::new(),
        });
        self.next
    }

    pub(super) fn remove(&mut self, id: u64) {
        self.entries.retain(|entry| entry.id != id);
    }

    pub(super) fn tick(&mut self) {
        if self.failed || self.entries.is_empty() {
            return;
        }
        if let Err(error) = self.draw() {
            // Cambios de resolución o de sesión: se vuelve a empezar. Si ni así, se apaga.
            eprintln!("lente del cristal: {error}");
            self.desktops.clear();
            self.failed = self.engine.take().is_none();
        }
    }

    fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        if self.engine.is_none() {
            self.engine = Some(Engine::new()?);
        }
        let Some(engine) = &self.engine else {
            return Ok(());
        };
        if self.settle > 0 {
            self.settle -= 1;
            return Ok(());
        }
        for desktop in &mut self.desktops {
            desktop.next(&engine.context)?;
        }
        for entry in &mut self.entries {
            let Some(at) = place(&entry.visual.cast()?, &self.roots)? else {
                continue;
            };
            let center = POINT {
                x: (at.x + at.width / 2.0) as i32,
                y: (at.y + at.height / 2.0) as i32,
            };
            // SAFETY: solo consulta el monitor de un punto.
            let monitor = unsafe { MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST) };
            let index = match self.desktops.iter().position(|d| d.monitor == monitor) {
                Some(index) => index,
                None => {
                    let mut desktop = Desktop::open(monitor, &engine.device)?;
                    desktop.next(&engine.context)?;
                    self.desktops.push(desktop);
                    self.desktops.len() - 1
                }
            };
            let radius = entry.clip.TopLeftRadius()?.X;
            if !self.excluded.contains(&at.window) {
                // SAFETY: la ventana es de este proceso.
                unsafe { SetWindowDisplayAffinity(at.window, WDA_EXCLUDEFROMCAPTURE)? };
                self.excluded.push(at.window);
                // La copia que ya se tenía incluye la ventana: se vuelve a empezar.
                self.desktops.clear();
                self.settle = 6;
                return Ok(());
            }
            let Some(desktop) = self.desktops.get(index) else {
                continue;
            };
            let Some(screen) = desktop.screen() else {
                continue;
            };
            let local = desktop.local(at.x as i32, at.y as i32);
            // Quieta y sin cambios detrás (contando lo que trae la lente): no se repinta.
            let reach = 90.0 * at.scale;
            let behind = (
                local.0 - reach,
                local.1 - reach,
                at.width + reach * 2.0,
                at.height + reach * 2.0,
            );
            let still = entry.drawn == Some((at, radius));
            if still && !desktop.changed_within(behind) {
                continue;
            }
            let pixels = desktop.pixels(&engine.context, behind)?;
            if still && pixels == entry.behind {
                continue;
            }
            entry.behind = pixels;
            entry.paint(engine, screen, local, at, radius)?;
            entry.drawn = Some((at, radius));
        }
        Ok(())
    }
}

impl Entry {
    fn paint(
        &mut self,
        engine: &Engine,
        screen: &ID3D11Texture2D,
        local: (f32, f32),
        at: Place,
        radius: f32,
    ) -> Result<(), Box<dyn Error>> {
        let size = (at.width as u32, at.height as u32);
        if self.swap.as_ref().is_none_or(|(_, held)| *held != size) {
            let swap = self.swap_chain(engine, size)?;
            self.swap = Some((swap, size));
        }
        let Some((swap, _)) = &self.swap else {
            return Ok(());
        };
        let material = self.material;
        let piece = Piece {
            width: at.width,
            height: at.height,
            radius: radius * at.scale,
            scale: at.scale,
            sigma: (material.blur * 0.35).max(2.0) * at.scale,
            saturation: material.saturation.max(1.3),
            dark: material.dark,
        };
        // SAFETY: el búfer 0 es el que toca pintar en una cadena de volteo.
        unsafe {
            let buffer: ID3D11Texture2D = swap.GetBuffer(0)?;
            let mut output = None;
            engine
                .device
                .CreateRenderTargetView(&buffer, None, Some(&mut output))?;
            let output = output.ok_or("sin destino")?;
            engine.render(screen, local, piece, &mut self.scratch, &output)?;
            swap.Present(0, DXGI_PRESENT(0)).ok()?;
        }
        Ok(())
    }

    /// Cadena nueva del tamaño de la pieza, ya puesta como fondo de su visual.
    fn swap_chain(
        &self,
        engine: &Engine,
        size: (u32, u32),
    ) -> Result<IDXGISwapChain1, Box<dyn Error>> {
        let description = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0,
            Height: size.1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        // SAFETY: la cadena se crea en el dispositivo de la lente y se entrega al compositor.
        unsafe {
            let dxgi: IDXGIDevice = engine.device.cast()?;
            let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let swap = factory.CreateSwapChainForComposition(&engine.device, &description, None)?;
            let interop: ICompositorInterop = self.compositor.cast()?;
            let surface = interop.CreateCompositionSurfaceForSwapChain(&swap)?;
            let brush = self.compositor.CreateSurfaceBrushWithSurface(&surface)?;
            brush.SetStretch(CompositionStretch::Fill)?;
            self.visual.SetBrush(&brush)?;
            Ok(swap)
        }
    }
}

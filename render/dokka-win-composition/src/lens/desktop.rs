//! Lo que hay en el monitor, por duplicación de DXGI, en una textura propia.

use std::error::Error;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::core::Interface;

pub(crate) struct Desktop {
    pub(crate) monitor: HMONITOR,
    duplication: IDXGIOutputDuplication,
    device: ID3D11Device,
    /// Esquina del monitor en el escritorio.
    origin: (i32, i32),
    screen: Option<ID3D11Texture2D>,
    /// Zonas del monitor que cambiaron en el último fotograma recogido.
    changed: Vec<RECT>,
}

impl Desktop {
    pub(crate) fn open(monitor: HMONITOR, device: &ID3D11Device) -> Result<Self, Box<dyn Error>> {
        // SAFETY: objetos DXGI del mismo dispositivo.
        unsafe {
            let adapter = device.cast::<IDXGIDevice>()?.GetAdapter()?;
            for index in 0.. {
                let output = adapter.EnumOutputs(index)?;
                let description = output.GetDesc()?;
                if description.Monitor == monitor {
                    let area = description.DesktopCoordinates;
                    return Ok(Self {
                        monitor,
                        duplication: output.cast::<IDXGIOutput1>()?.DuplicateOutput(device)?,
                        device: device.clone(),
                        origin: (area.left, area.top),
                        screen: None,
                        changed: Vec::new(),
                    });
                }
            }
        }
        Err("no se encontró el monitor de la ventana".into())
    }

    /// Recoge el siguiente fotograma, si lo hay; `true` si la imagen cambió.
    pub(crate) fn next(&mut self, context: &ID3D11DeviceContext) -> Result<bool, Box<dyn Error>> {
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource = None;
        self.changed.clear();
        // SAFETY: cada fotograma adquirido se libera antes de pedir otro.
        unsafe {
            match self
                .duplication
                .AcquireNextFrame(0, &mut info, &mut resource)
            {
                Err(error) if error.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(false),
                Err(error) => return Err(error.into()),
                Ok(()) => {}
            }
            // Un fotograma sin presentación solo trae el cursor.
            let fresh = info.LastPresentTime != 0 || self.screen.is_none();
            if let Some(resource) = resource.filter(|_| fresh) {
                let frame: ID3D11Texture2D = resource.cast()?;
                if self.screen.is_none() {
                    let all = RECT {
                        left: 0,
                        top: 0,
                        right: i32::MAX,
                        bottom: i32::MAX,
                    };
                    self.changed.push(all);
                    let mut description = D3D11_TEXTURE2D_DESC::default();
                    frame.GetDesc(&mut description);
                    description.BindFlags = D3D11_BIND_SHADER_RESOURCE.0 as u32;
                    description.MiscFlags = 0;
                    description.Usage = D3D11_USAGE_DEFAULT;
                    self.device
                        .CreateTexture2D(&description, None, Some(&mut self.screen))?;
                }
                if let Some(screen) = &self.screen {
                    context.CopyResource(screen, &frame);
                }
                self.read_changes(info.TotalMetadataBufferSize)?;
            }
            self.duplication.ReleaseFrame()?;
            Ok(fresh)
        }
    }

    /// Apunta las zonas repintadas y las movidas (al desplazar una ventana o su contenido).
    ///
    /// # Safety
    /// Hay que llamarla con un fotograma adquirido y sin liberar.
    unsafe fn read_changes(&mut self, bytes: u32) -> Result<(), Box<dyn Error>> {
        if bytes == 0 {
            return Ok(());
        }
        let mut moved = vec![
            DXGI_OUTDUPL_MOVE_RECT::default();
            bytes as usize / size_of::<DXGI_OUTDUPL_MOVE_RECT>() + 1
        ];
        let mut dirty = vec![RECT::default(); bytes as usize / size_of::<RECT>() + 1];
        let (mut used_moved, mut used_dirty) = (0, 0);
        // SAFETY: cada búfer mide lo que se declara y el fotograma sigue adquirido.
        unsafe {
            self.duplication.GetFrameMoveRects(
                size_of_val(moved.as_slice()) as u32,
                moved.as_mut_ptr(),
                &mut used_moved,
            )?;
            self.duplication.GetFrameDirtyRects(
                size_of_val(dirty.as_slice()) as u32,
                dirty.as_mut_ptr(),
                &mut used_dirty,
            )?;
        }
        moved.truncate(used_moved as usize / size_of::<DXGI_OUTDUPL_MOVE_RECT>());
        dirty.truncate(used_dirty as usize / size_of::<RECT>());
        self.changed
            .extend(moved.iter().map(|area| area.DestinationRect));
        self.changed.append(&mut dirty);
        Ok(())
    }

    /// `true` si algo cambió dentro del rectángulo (en píxeles del monitor).
    pub(crate) fn changed_within(&self, (x, y, width, height): (f32, f32, f32, f32)) -> bool {
        self.changed.iter().any(|area| {
            (area.left as f32) < x + width
                && area.right as f32 > x
                && (area.top as f32) < y + height
                && area.bottom as f32 > y
        })
    }

    /// Los píxeles de una zona del monitor, para saber si de verdad cambió. Hace falta porque el
    /// propio dibujo de la lente se anuncia como un cambio en pantalla.
    pub(crate) fn pixels(
        &self,
        context: &ID3D11DeviceContext,
        (x, y, width, height): (f32, f32, f32, f32),
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        let Some(screen) = &self.screen else {
            return Ok(Vec::new());
        };
        let mut description = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: `screen` es una textura viva.
        unsafe { screen.GetDesc(&mut description) };
        let area = D3D11_BOX {
            left: (x.max(0.0) as u32).min(description.Width),
            top: (y.max(0.0) as u32).min(description.Height),
            front: 0,
            right: ((x + width).max(0.0) as u32).min(description.Width),
            bottom: ((y + height).max(0.0) as u32).min(description.Height),
            back: 1,
        };
        if area.right <= area.left || area.bottom <= area.top {
            return Ok(Vec::new());
        }
        description.Width = area.right - area.left;
        description.Height = area.bottom - area.top;
        description.Usage = D3D11_USAGE_STAGING;
        description.BindFlags = 0;
        description.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        let row = description.Width as usize * 4;
        let mut pixels = Vec::with_capacity(row * description.Height as usize);
        // SAFETY: la zona cabe en la pantalla y cada fila se lee dentro de su paso.
        unsafe {
            self.device
                .CreateTexture2D(&description, None, Some(&mut staging))?;
            let staging = staging.ok_or("sin copia")?;
            context.CopySubresourceRegion(&staging, 0, 0, 0, 0, screen, 0, Some(&area));
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            for line in 0..description.Height {
                let start = mapped
                    .pData
                    .cast::<u8>()
                    .add((line * mapped.RowPitch) as usize);
                pixels.extend_from_slice(std::slice::from_raw_parts(start, row));
            }
            context.Unmap(&staging, 0);
        }
        Ok(pixels)
    }

    pub(crate) fn local(&self, x: i32, y: i32) -> (f32, f32) {
        ((x - self.origin.0) as f32, (y - self.origin.1) as f32)
    }

    pub(crate) fn screen(&self) -> Option<&ID3D11Texture2D> {
        self.screen.as_ref()
    }
}

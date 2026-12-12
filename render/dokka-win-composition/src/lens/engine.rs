//! Las tres pasadas del cristal: reducir lo de detrás, desenfocarlo y curvarlo en el borde.

use std::error::Error;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{PCSTR, s};

const SHADER: &str = include_str!("glass.hlsl");
/// Cuánto se separan el rojo y el azul al curvarse, y cuánto aumenta el centro.
const DISPERSION: f32 = 0.06;
const MAGNIFY: f32 = 0.012;
/// Franja de la lente y desvío máximo, en píxeles lógicos.
const BEZEL: f32 = 28.0;
const BEND: f32 = 60.0;
/// Por cuánto se reduce el fondo antes de desenfocarlo.
const SHRINK: f32 = 2.0;

/// Una pieza de cristal, en píxeles de pantalla.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Piece {
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) radius: f32,
    pub(crate) scale: f32,
    /// Desenfoque (desviación), ya en píxeles de pantalla.
    pub(crate) sigma: f32,
    pub(crate) saturation: f32,
    pub(crate) dark: bool,
}

pub(crate) struct Target {
    view: ID3D11RenderTargetView,
    input: ID3D11ShaderResourceView,
    size: (u32, u32),
}

pub(crate) struct Engine {
    pub(crate) device: ID3D11Device,
    pub(crate) context: ID3D11DeviceContext,
    vertex: ID3D11VertexShader,
    shrink: ID3D11PixelShader,
    blur: ID3D11PixelShader,
    glass: ID3D11PixelShader,
    sampler: ID3D11SamplerState,
    constants: ID3D11Buffer,
}

type Constants = [[f32; 4]; 7];

fn compile(entry: PCSTR, profile: PCSTR) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut code = None;
    // SAFETY: el texto vive durante la llamada y los punteros de salida son locales.
    unsafe {
        D3DCompile(
            SHADER.as_ptr().cast(),
            SHADER.len(),
            s!("glass.hlsl"),
            None,
            None,
            entry,
            profile,
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            None,
        )?;
        let code = code.ok_or("sin código")?;
        Ok(
            std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize())
                .to_vec(),
        )
    }
}

/// El mayor desvío del perfil de lente, para dejarlo entre 0 y 1.
fn snell_max() -> f32 {
    (0..=256)
        .map(|step| {
            let x = (step as f32 / 256.0).max(1e-4);
            let u = 1.0 - x;
            let slope = u.powi(3) / (1.0 - u.powi(4)).max(1e-6).powf(0.75) * 2.5;
            let angle = slope.atan();
            (angle - (angle.sin() / 1.5).asin()).tan()
        })
        .fold(1e-3, f32::max)
}

impl Engine {
    pub(crate) fn new() -> Result<Self, Box<dyn Error>> {
        // SAFETY: creación estándar de Direct3D 11.
        unsafe {
            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device: ID3D11Device = device.ok_or("sin dispositivo")?;
            let mut vertex = None;
            device.CreateVertexShader(
                &compile(s!("vs"), s!("vs_4_0"))?,
                None,
                Some(&mut vertex),
            )?;
            let pixel = |entry: PCSTR| -> Result<ID3D11PixelShader, Box<dyn Error>> {
                let mut shader = None;
                device.CreatePixelShader(
                    &compile(entry, s!("ps_4_0"))?,
                    None,
                    Some(&mut shader),
                )?;
                Ok(shader.ok_or("sin sombreador")?)
            };
            let (shrink, blur, glass) = (
                pixel(s!("ps_down"))?,
                pixel(s!("ps_blur"))?,
                pixel(s!("ps_glass"))?,
            );
            let mut sampler = None;
            device.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                    ComparisonFunc: D3D11_COMPARISON_NEVER,
                    MaxLOD: f32::MAX,
                    ..Default::default()
                },
                Some(&mut sampler),
            )?;
            let mut constants = None;
            device.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: size_of::<Constants>() as u32,
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut constants),
            )?;
            Ok(Self {
                vertex: vertex.ok_or("sin sombreador de vértices")?,
                shrink,
                blur,
                glass,
                sampler: sampler.ok_or("sin muestreador")?,
                constants: constants.ok_or("sin constantes")?,
                context: context.ok_or("sin contexto")?,
                device,
            })
        }
    }

    fn target(&self, width: u32, height: u32) -> Result<Target, Box<dyn Error>> {
        let description = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            ..Default::default()
        };
        // SAFETY: descripción válida y punteros de salida locales.
        unsafe {
            let mut texture = None;
            self.device
                .CreateTexture2D(&description, None, Some(&mut texture))?;
            let texture = texture.ok_or("sin textura")?;
            let (mut view, mut input) = (None, None);
            self.device
                .CreateRenderTargetView(&texture, None, Some(&mut view))?;
            self.device
                .CreateShaderResourceView(&texture, None, Some(&mut input))?;
            Ok(Target {
                view: view.ok_or("sin vista")?,
                input: input.ok_or("sin entrada")?,
                size: (width, height),
            })
        }
    }

    fn pass(
        &self,
        shader: &ID3D11PixelShader,
        source: &ID3D11ShaderResourceView,
        target: &ID3D11RenderTargetView,
        size: (f32, f32),
        constants: &Constants,
    ) {
        let viewport = D3D11_VIEWPORT {
            Width: size.0,
            Height: size.1,
            MaxDepth: 1.0,
            ..Default::default()
        };
        // SAFETY: recursos del mismo dispositivo; la entrada se suelta al terminar.
        unsafe {
            let context = &self.context;
            context.OMSetRenderTargets(Some(&[None]), None);
            context.UpdateSubresource(&self.constants, 0, None, constants.as_ptr().cast(), 0, 0);
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(&self.vertex, None);
            context.PSSetShader(shader, None);
            context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            context.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            context.PSSetShaderResources(0, Some(&[Some(source.clone())]));
            context.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            context.RSSetViewports(Some(&[viewport]));
            context.Draw(3, 0);
            context.PSSetShaderResources(0, Some(&[None]));
        }
    }

    /// Pinta en `output` la pieza que está en `at` dentro de `screen`. `scratch` guarda las dos
    /// texturas de trabajo para no crearlas en cada fotograma.
    pub(crate) fn render(
        &self,
        screen: &ID3D11Texture2D,
        at: (f32, f32),
        piece: Piece,
        scratch: &mut Option<[Target; 2]>,
        output: &ID3D11RenderTargetView,
    ) -> Result<(), Box<dyn Error>> {
        let Piece {
            width,
            height,
            radius,
            scale,
            sigma,
            saturation,
            dark,
        } = piece;
        let short = width.min(height);
        let bezel = (short * 0.35).clamp(4.0 * scale, BEZEL * scale);
        let bend = (short * 0.8).min(BEND * scale);
        let ceiling = 0.05 * short;
        // El recorte de la pantalla, con margen para el desenfoque y para lo que trae la lente.
        let margin = (3.0 * sigma + bend * (1.0 + DISPERSION) + ceiling + 2.0).ceil();
        let (x, y) = ((at.0 - margin).floor(), (at.1 - margin).floor());
        let small = (
            ((width + margin * 2.0) / SHRINK).ceil(),
            ((height + margin * 2.0) / SHRINK).ceil(),
        );
        let spread = (sigma * sigma - (SHRINK * SHRINK - 1.0) / 12.0)
            .max(0.0)
            .sqrt()
            / SHRINK;
        let pairs = (3.0 * spread).ceil().min(63.0);

        let wanted = (small.0 as u32, small.1 as u32);
        if scratch
            .as_ref()
            .is_none_or(|[first, _]| first.size != wanted)
        {
            *scratch = Some([
                self.target(wanted.0, wanted.1)?,
                self.target(wanted.0, wanted.1)?,
            ]);
        }
        let Some([first, second]) = scratch.as_ref() else {
            return Err("sin texturas".into());
        };
        let mut description = D3D11_TEXTURE2D_DESC::default();
        let mut source = None;
        // SAFETY: `screen` es una textura viva de este dispositivo.
        unsafe {
            screen.GetDesc(&mut description);
            self.device
                .CreateShaderResourceView(screen, None, Some(&mut source))?;
        }
        let source = source.ok_or("sin pantalla")?;
        let zero = [0.0; 4];
        let inverse = [1.0 / small.0, 1.0 / small.1, small.0, small.1];
        let texel = [
            1.0 / description.Width as f32,
            1.0 / description.Height as f32,
            0.0,
            0.0,
        ];
        let shrink = [[x, y, SHRINK, 0.0], texel, zero, zero, zero, zero, zero];
        self.pass(&self.shrink, &source, &first.view, small, &shrink);
        let across = [
            [1.0, 0.0, spread, pairs],
            inverse,
            zero,
            zero,
            zero,
            zero,
            zero,
        ];
        self.pass(&self.blur, &first.input, &second.view, small, &across);
        let down = [
            [0.0, 1.0, spread, pairs],
            inverse,
            zero,
            zero,
            zero,
            zero,
            zero,
        ];
        self.pass(&self.blur, &second.input, &first.view, small, &down);
        // Aclarado, luminosidad mínima y máxima y fuerza del filo, según el material.
        let (lift, low, high, light) = if dark {
            (0.0, 0.08, 0.65, 0.75)
        } else {
            (0.01, 0.23, 0.78, 0.85)
        };
        let glass = [
            [width, height, radius, bezel],
            [bend, snell_max(), DISPERSION, saturation],
            [at.0 - x, at.1 - y, SHRINK, MAGNIFY],
            inverse,
            [scale, light, lift, 3.0 * scale],
            [-1.0, -1.0, ceiling, 0.5],
            [low, high, 0.0, 0.0],
        ];
        self.pass(&self.glass, &first.input, output, (width, height), &glass);
        Ok(())
    }
}

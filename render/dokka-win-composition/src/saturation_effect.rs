//! Efecto de saturación (`D2D1Saturation`) para el compositor: avivar o apagar los colores de lo
//! que hay detrás del cristal. Una sola fuente y una sola propiedad, `Saturation`.

use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{
    IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl,
};
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::CLSID_D2D1Saturation;
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    GRAPHICS_EFFECT_PROPERTY_MAPPING, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT,
    IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
};
use windows::core::{Error, GUID, HSTRING, Interface, Result};
use windows_core::implement;

/// Nombre de la propiedad dentro del efecto.
const SATURATION_NAME: &str = "Saturation";

/// Saturación de la fuente: 1,0 la deja igual; más, la aviva.
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct SaturationEffect {
    amount: f32,
    source: IGraphicsEffectSource,
}

impl IGraphicsEffectSource_Impl for SaturationEffect_Impl {}

impl IGraphicsEffect_Impl for SaturationEffect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::from("Saturation"))
    }

    fn SetName(&self, _name: &HSTRING) -> Result<()> {
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for SaturationEffect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(CLSID_D2D1Saturation)
    }

    fn GetNamedPropertyMapping(
        &self,
        name: &windows_core::PCWSTR,
        index: *mut u32,
        mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        // SAFETY: el sistema entrega una cadena terminada en cero válida durante la llamada.
        let requested = unsafe { name.to_string() }.map_err(|_| Error::from(E_INVALIDARG))?;
        if requested != SATURATION_NAME {
            return Err(Error::from(E_INVALIDARG));
        }
        // SAFETY: el sistema garantiza punteros válidos para escribir el índice y el modo.
        unsafe {
            index.write(0);
            mapping.write(GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT);
        }
        Ok(())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(1)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        if index == 0 {
            PropertyValue::CreateSingle(self.amount)?.cast()
        } else {
            Err(Error::from(E_INVALIDARG))
        }
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        if index != 0 {
            return Err(Error::from(E_INVALIDARG));
        }
        Ok(self.source.clone())
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

/// Envuelve `source` en una saturación de `amount`.
pub(crate) fn saturate(source: IGraphicsEffectSource, amount: f32) -> IGraphicsEffect {
    SaturationEffect { amount, source }.into()
}

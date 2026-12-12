//! Gota de cristal: desenfoca lo que tiene debajo en la ventana, lleva su tinte,
//! un filo de luz en el borde y un icono. Pensada para moverse cada fotograma.

use dokka_scene::{Icon, Panel};
use windows::UI::Composition::{
    CompositionColorBrush, CompositionRoundedRectangleGeometry, Compositor, ContainerVisual,
    RectangleClip, ShapeVisual, SpriteVisual,
};
use windows::core::{HSTRING, Result};
use windows_numerics::{Vector2, Vector3};

use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_blur_factory};
use crate::icon_layer::IconLayer;
use crate::painter::Painter;
use crate::windows_color::windows_color;

/// Desenfoque del fondo visto a través de la gota: el del cristal compartido, no uno propio.
const BLUR: f32 = dokka_glass::presets::DROP.blur;

pub(crate) struct DropLayer {
    glass: SpriteVisual,
    clip: RectangleClip,
    shape: ShapeVisual,
    outline: CompositionRoundedRectangleGeometry,
    fill: CompositionColorBrush,
    icon: IconLayer,
    /// Recorta el icono a su hueco: al escalarlo, el borde de su superficie
    /// asoma como una raya.
    icon_clip: RectangleClip,
}

impl DropLayer {
    pub(crate) fn add(
        compositor: &Compositor,
        painter: &Painter,
        parent: &ContainerVisual,
        panel: &Panel,
        icon: &Icon,
    ) -> Result<Self> {
        let brush = create_blur_factory(compositor)?.CreateBrush()?;
        brush.SetSourceParameter(
            &HSTRING::from(SOURCE_NAME),
            &compositor.CreateBackdropBrush()?,
        )?;
        brush
            .Properties()?
            .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), BLUR)?;
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetBrush(&brush)?;
        let clip = compositor.CreateRectangleClip()?;
        glass.SetClip(&clip)?;

        let outline = compositor.CreateRoundedRectangleGeometry()?;
        let inset = panel.border_width / 2.0;
        outline.SetOffset(Vector2 { X: inset, Y: inset })?;
        let fill = compositor.CreateColorBrushWithColor(windows_color(panel.tint))?;
        let body = compositor.CreateSpriteShapeWithGeometry(&outline)?;
        body.SetFillBrush(&fill)?;
        body.SetStrokeBrush(&crate::tile_brushes::edge_brush(compositor, panel.border)?)?;
        body.SetStrokeThickness(panel.border_width)?;
        let sheen = compositor.CreateSpriteShapeWithGeometry(&outline)?;
        sheen.SetFillBrush(&crate::tile_brushes::sheen_brush(compositor, panel.border)?)?;
        let shape = compositor.CreateShapeVisual()?;
        shape.Shapes()?.Append(&body)?;
        shape.Shapes()?.Append(&sheen)?;

        let children = parent.Children()?;
        children.InsertAtTop(&glass)?;
        children.InsertAtTop(&shape)?;
        let holder = compositor.CreateContainerVisual()?;
        let icon_clip = compositor.CreateRectangleClip()?;
        holder.SetClip(&icon_clip)?;
        children.InsertAtTop(&holder)?;
        Ok(Self {
            glass,
            clip,
            shape,
            outline,
            fill,
            icon: IconLayer::add(compositor, painter, &holder, icon)?,
            icon_clip,
        })
    }

    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        painter: &Painter,
        panel: &Panel,
        icon: &Icon,
    ) -> Result<()> {
        let bounds = panel.bounds;
        let offset = Vector3 {
            X: bounds.x,
            Y: bounds.y,
            Z: 0.0,
        };
        let size = Vector2 {
            X: bounds.width,
            Y: bounds.height,
        };
        let radius = Vector2 {
            X: panel.corner_radius,
            Y: panel.corner_radius,
        };
        self.glass.SetOffset(offset)?;
        self.glass.SetSize(size)?;
        self.clip.SetRight(size.X)?;
        self.clip.SetBottom(size.Y)?;
        self.clip.SetTopLeftRadius(radius)?;
        self.clip.SetTopRightRadius(radius)?;
        self.clip.SetBottomLeftRadius(radius)?;
        self.clip.SetBottomRightRadius(radius)?;
        self.shape.SetOffset(offset)?;
        self.shape.SetSize(size)?;
        self.outline.SetSize(Vector2 {
            X: (size.X - panel.border_width).max(0.0),
            Y: (size.Y - panel.border_width).max(0.0),
        })?;
        self.outline.SetCornerRadius(Vector2 {
            X: (radius.X - panel.border_width / 2.0).max(0.0),
            Y: (radius.Y - panel.border_width / 2.0).max(0.0),
        })?;
        self.fill.SetColor(windows_color(panel.tint))?;
        self.icon_clip.SetLeft(icon.x)?;
        self.icon_clip.SetTop(icon.y)?;
        self.icon_clip.SetRight(icon.x + icon.side)?;
        self.icon_clip.SetBottom(icon.y + icon.side)?;
        self.icon.update(compositor, painter, icon)
    }
}

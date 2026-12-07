use dokka_scene::Color;

/// Estilo con el que se ve un widget.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WidgetStyle {
    /// A todo color, con fondo opaco.
    #[default]
    FullColor,
    /// Cristal: se ve el escritorio desenfocado y el contenido va en blanco.
    Clear,
    /// Cristal del color que elija la persona.
    Tinted,
}

/// Cómo se ve un widget.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidgetLook {
    /// Estilo.
    pub style: WidgetStyle,
    /// Modo oscuro.
    pub dark: bool,
    /// Color del estilo teñido.
    pub tint: Color,
    /// Cuánto cuerpo tiene el cristal, de 0 (muy transparente) a 1 (denso).
    pub glass: f32,
}

impl Default for WidgetLook {
    fn default() -> Self {
        Self {
            style: WidgetStyle::FullColor,
            dark: false,
            tint: Color::rgba(150, 88, 170, 255),
            glass: 0.5,
        }
    }
}

/// Colores con los que se dibuja el contenido.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidgetPalette {
    /// Fondo de la tarjeta.
    pub background: Color,
    /// Filo de la tarjeta.
    pub border: Color,
    /// Texto principal.
    pub primary: Color,
    /// Texto secundario.
    pub secondary: Color,
    /// Líneas finas.
    pub line: Color,
    /// `true` si el fondo deja pasar el escritorio y hay que desenfocarlo.
    pub blurs: bool,
    /// `true` si se usan los colores propios del contenido. En los estilos de
    /// cristal se cambian por el principal.
    pub colorful: bool,
}

const WHITE: Color = Color::rgba(255, 255, 255, 255);
const BLACK: Color = Color::rgba(0, 0, 0, 255);

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        alpha: alpha.clamp(0.0, 255.0) as u8,
        ..color
    }
}

/// Mezcla `color` con `other`; `amount` es la parte de `other`.
fn mix(color: Color, other: Color, amount: f32) -> Color {
    let part = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * amount.clamp(0.0, 1.0)) as u8
    };
    Color {
        red: part(color.red, other.red),
        green: part(color.green, other.green),
        blue: part(color.blue, other.blue),
        alpha: color.alpha,
    }
}

fn full_color(dark: bool) -> WidgetPalette {
    let (background, border, primary, secondary, line) = if dark {
        (
            Color::rgba(28, 28, 30, 255),
            with_alpha(WHITE, 36.0),
            WHITE,
            Color::rgba(152, 152, 157, 255),
            with_alpha(WHITE, 38.0),
        )
    } else {
        (
            Color::rgba(248, 248, 248, 255),
            with_alpha(BLACK, 40.0),
            BLACK,
            Color::rgba(128, 128, 128, 255),
            with_alpha(BLACK, 32.0),
        )
    };
    WidgetPalette {
        background,
        border,
        primary,
        secondary,
        line,
        blurs: false,
        colorful: true,
    }
}

fn glass(background: Color, border: Color, primary: Color) -> WidgetPalette {
    WidgetPalette {
        background,
        border,
        primary,
        secondary: with_alpha(primary, 172.0),
        line: with_alpha(primary, 80.0),
        blurs: true,
        colorful: false,
    }
}

/// Los colores de un widget con ese aspecto.
pub fn widget_palette(look: &WidgetLook) -> WidgetPalette {
    let body = look.glass.clamp(0.0, 1.0) * 2.0;
    match look.style {
        WidgetStyle::FullColor => full_color(look.dark),
        WidgetStyle::Clear => {
            let background = if look.dark {
                with_alpha(BLACK, 96.0 * body)
            } else {
                with_alpha(WHITE, 40.0 * body)
            };
            let border = with_alpha(WHITE, if look.dark { 60.0 } else { 120.0 });
            glass(background, border, WHITE)
        }
        WidgetStyle::Tinted => {
            let border = with_alpha(mix(look.tint, WHITE, 0.6), 130.0);
            if look.dark {
                let background = with_alpha(mix(look.tint, BLACK, 0.72), 150.0 + 70.0 * body);
                let ink = mix(with_alpha(look.tint, 255.0), WHITE, 0.55);
                glass(background, border, ink)
            } else {
                let background = with_alpha(look.tint, 130.0 + 60.0 * body);
                glass(background, border, WHITE)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_full_color_is_opaque_and_keeps_its_colors() {
        for style in [
            WidgetStyle::FullColor,
            WidgetStyle::Clear,
            WidgetStyle::Tinted,
        ] {
            let palette = widget_palette(&WidgetLook {
                style,
                ..WidgetLook::default()
            });
            let full = style == WidgetStyle::FullColor;
            assert_eq!(palette.colorful, full);
            assert_eq!(palette.background.alpha == 255, full);
        }
    }

    #[test]
    fn denser_glass_covers_more() {
        let alpha = |glass| {
            let look = WidgetLook {
                style: WidgetStyle::Clear,
                glass,
                ..WidgetLook::default()
            };
            widget_palette(&look).background.alpha
        };
        assert!(alpha(0.1) < alpha(0.9));
    }
}

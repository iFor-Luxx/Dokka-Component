//! Pintor web: dibuja en un `<canvas>` lo que describe una `Scene`.
//!
//! Es el equivalente en el navegador de `dokka-win-composition`: recibe datos
//! de `dokka-scene` y los pinta. No decide qué dibujar ni conoce ningún componente.

mod css_color;
mod dark_theme;
mod demo;
mod device_scale;
mod embedded;
mod fonts;
mod lens;
mod liquid_glass;
mod load_image;
mod paint_backdrop;
mod paint_drawing;
mod paint_frost;
mod paint_fused;
mod paint_glass;
mod paint_gradual_blur;
mod paint_label;
mod paint_marks;
mod paint_panel;
mod paint_pointer;
mod paint_scene;
mod paint_shadow;
mod paint_text;
mod paint_thumbnail;
mod paint_tile;
mod paint_wallpaper;
mod rounded_rect;
mod site_messages;
mod site_theme;
mod stage;

pub use css_color::css_color;
pub use dark_theme::{SiteTheme, darken, site_theme};
pub use demo::{Demo, Input, Response, centered, contains};
pub use embedded::set_embedded;
pub use fonts::load_icon_font;
pub use liquid_glass::paint_liquid_glass;
pub use load_image::load_bitmap;
pub use paint_backdrop::{backdrop_color, paint_backdrop};
pub use paint_drawing::{paint_drawing, paint_icon};
pub use paint_frost::paint_frost;
pub use paint_fused::{paint_fluid, paint_fused};
pub use paint_glass::{glass_card, paint_glass, paint_veil};
pub use paint_gradual_blur::paint_gradual_blur;
pub use paint_label::paint_label;
pub use paint_marks::{paint_cursor, paint_divider, paint_dot};
pub use paint_panel::paint_panel;
pub use paint_pointer::paint_pointer;
pub use paint_scene::{paint_overlay, paint_scene};
pub use paint_shadow::paint_shadow;
pub use paint_text::{paint_text, paint_text_optical, paint_text_squashed, text_width};
pub use paint_thumbnail::paint_thumbnail;
pub use paint_tile::{paint_drop, paint_lens, paint_lifted, paint_tile};
pub use paint_wallpaper::paint_wallpaper;
pub use rounded_rect::clip_rounded;
pub use site_theme::site_is_dark;
pub use stage::run;

//! Lo que dicen las notificaciones de muestra, con sus iconos de app.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, IconImage, Shape};
use lucide_icons::Icon;

#[derive(Debug, Clone, Copy)]
pub(crate) enum App {
    Mail,
    Messages,
    Calendar,
}

pub(crate) struct Message {
    pub app: App,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub body: &'static str,
}

const fn message(
    app: App,
    title: &'static str,
    subtitle: &'static str,
    body: &'static str,
) -> Message {
    Message {
        app,
        title,
        subtitle,
        body,
    }
}

/// Las que van llegando una a una.
pub(crate) const ARRIVING: [Message; 3] = [
    message(
        App::Calendar,
        "Reunión de diseño",
        "",
        "En 10 minutos · Sala 2",
    ),
    message(
        App::Messages,
        "Marta",
        "",
        "¿Comemos juntos? Hay un sitio nuevo al lado de la estación.",
    ),
    message(
        App::Mail,
        "Ana Torres",
        "Presupuesto de abril",
        "Te dejo la última versión con los cambios que comentamos.",
    ),
];

/// La que espera respuesta.
pub(crate) const WAITING: Message = message(
    App::Messages,
    "Marta",
    "",
    "¿Comemos juntos? Hay un sitio nuevo al lado de la estación.",
);

/// Las de una misma app, de la más nueva a la más antigua.
pub(crate) const GROUP: [Message; 4] = [
    message(App::Messages, "Marta", "", "Vale, te espero en la puerta."),
    message(App::Messages, "Luis", "", "He subido las fotos del viaje."),
    message(
        App::Messages,
        "Equipo",
        "Carla",
        "La demo queda para el viernes a las 12, confirmad si podéis.",
    ),
    message(App::Messages, "Mamá", "", "Llámame cuando puedas."),
];

pub(crate) fn app_icon(app: App) -> IconImage {
    let (color, glyph) = match app {
        App::Mail => (Color::rgba(30, 140, 250, 255), Icon::Mail),
        App::Messages => (Color::rgba(48, 209, 88, 255), Icon::MessageCircle),
        App::Calendar => (Color::rgba(255, 69, 58, 255), Icon::Calendar),
    };
    IconImage::Drawing(Arc::new(Drawing {
        shapes: vec![
            Shape::RoundedRect {
                x: 8.0,
                y: 8.0,
                width: 84.0,
                height: 84.0,
                radius: 20.0,
                color,
            },
            Shape::Glyph {
                glyph: glyph.unicode(),
                x: 50.0,
                y: 50.0,
                size: 48.0,
                color: Color::rgba(255, 255, 255, 255),
            },
        ],
    }))
}

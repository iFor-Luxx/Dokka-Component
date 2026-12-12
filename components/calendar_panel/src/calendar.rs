//! El calendario: mes y año con su flecha, la píldora de mes y los días. Es
//! el mismo en el panel del reloj y en Date Picker.

use std::sync::Arc;

use dokka_nav_pill::{
    Liquid, NavHalf, NavPillIcons, nav_pill_divider, nav_pill_highlight, nav_pill_icons,
    nav_pill_panel,
};
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Size, Text, TextAlign};
use dokka_theme::Theme;
use dokka_wheel_picker::{Wheel, WheelColumn, wheel_columns};

use crate::month::{calendar_month, month_names};
use crate::navigation::calendar_pill_props;
use crate::parts::{Parts, faded};
use crate::props::Date;

/// Ancho del calendario.
pub const CALENDAR_WIDTH: f32 = 370.0;
const SIDE: f32 = 16.0;
const CELL_WIDTH: f32 = (CALENDAR_WIDTH - SIDE * 2.0) / 7.0;
const CELL_HEIGHT: f32 = 51.0;
/// Alturas del centro del título, de los días de la semana y de la primera.
pub(crate) const TITLE_Y: f32 = 26.0;
const WEEKDAY_Y: f32 = 58.0;
const FIRST_DAY_Y: f32 = 92.0;
/// Del centro de la última semana al borde de abajo.
const BOTTOM: f32 = 30.0;
const HEADER: f32 = 48.0;
/// Alto con las ruedas de mes y año, que no cambia al girarlas.
const WHEELS_CALENDAR_HEIGHT: f32 = FIRST_DAY_Y + CELL_HEIGHT * 4.0 + BOTTOM;
/// Anchos de las ruedas de mes y año.
pub const MONTH_WIDTHS: [f32; 2] = [150.0, 90.0];

const TITLE_SIZE: f32 = 17.0;
const DAY_SIZE: f32 = 20.0;
const SELECTED_SIZE: f32 = 24.0;
const WEEKDAY_SIZE: f32 = 11.5;
const DAY_CIRCLE: f32 = 44.0;
/// Fondo del día elegido: el azul, muy suave.
const CIRCLE_STRENGTH: f32 = 0.14;
const SUNDAY_FIRST: [&str; 7] = ["DOM", "LUN", "MAR", "MIÉ", "JUE", "VIE", "SÁB"];
const MONDAY_FIRST: [&str; 7] = ["LUN", "MAR", "MIÉ", "JUE", "VIE", "SÁB", "DOM"];

/// Lo que necesita el calendario.
#[derive(Debug, Clone, Copy)]
pub struct CalendarProps<'a> {
    /// Año y mes a la vista.
    pub shown: (u16, u16),
    pub selected: Date,
    pub today: Date,
    pub monday_first: bool,
    /// Ruedas de mes y de año, si están en lugar de los días, y los textos de
    /// la de año.
    pub wheels: Option<(&'a Wheel, &'a Wheel, &'a [String])>,
    /// Cuánto se ve, de 0 a 1, para aparecer con la tarjeta.
    pub opacity: f32,
    /// Mitad de la píldora bajo el cursor.
    pub hovered: Option<NavHalf>,
    /// Movimiento de la píldora; `Liquid::default()` la deja quieta.
    pub liquid: Liquid,
    /// Cambio de mes en curso, o `None` si el mes está quieto.
    pub slide: Option<MonthSlide>,
}

/// Un cambio de mes a medias: el mes que sale se desliza y se aclara mientras llega el nuevo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonthSlide {
    /// El mes que se está yendo.
    pub from: (u16, u16),
    /// De 0 (acaba de empezar) a 1 (terminó).
    pub progress: f32,
    /// Si se avanza al mes siguiente; con `false`, al anterior.
    pub forward: bool,
}

/// Qué hay en un punto del calendario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarHit {
    /// Mes y año: abre o cierra sus ruedas.
    Title,
    Previous,
    Next,
    Day(u16),
}

/// Columna del día 1, número de días y título del mes.
fn month_layout(shown: (u16, u16), monday_first: bool) -> (u16, u16, String) {
    let month = calendar_month((shown.0, shown.1, 1), 0, monday_first);
    let first = if monday_first {
        (month.first_column + 6) % 7
    } else {
        month.first_column
    };
    (first, month.days, month.title)
}

fn day_center(x: f32, y: f32, first: u16, day: u16) -> (f32, f32) {
    let cell = first + day - 1;
    (
        x + SIDE + (f32::from(cell % 7) + 0.5) * CELL_WIDTH,
        y + FIRST_DAY_Y + f32::from(cell / 7) * CELL_HEIGHT,
    )
}

/// Ancho aproximado del título, para colocar su flecha justo detrás.
fn title_width(title: &str) -> f32 {
    title
        .chars()
        .map(|letter| match letter {
            'i' | 'l' | 'j' => 4.3,
            ' ' => 4.6,
            'r' | 't' | 'f' => 6.2,
            'm' => 14.4,
            'M' => 15.0,
            '0'..='9' => 9.2,
            letter if letter.is_uppercase() => 11.2,
            _ => 9.4,
        })
        .sum()
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Alto del calendario: el de las semanas que tiene el mes a la vista.
pub fn calendar_height(props: &CalendarProps<'_>) -> f32 {
    if props.wheels.is_some() {
        return WHEELS_CALENDAR_HEIGHT;
    }
    let (first, days, _) = month_layout(props.shown, props.monday_first);
    let weeks = (first + days).div_ceil(7);
    FIRST_DAY_Y + CELL_HEIGHT * f32::from(weeks.saturating_sub(1)) + BOTTOM
}

/// Tamaño que cabe cualquier mes (seis semanas), para reservar sitio antes de
/// saber cuál se muestra. El de un mes concreto es `calendar_panel_size`.
pub fn calendar_size() -> Size {
    Size {
        width: CALENDAR_WIDTH,
        height: FIRST_DAY_Y + CELL_HEIGHT * 5.0 + BOTTOM,
    }
}

/// Centro de las ruedas de mes y año, para el calendario en (`x`, `y`).
pub fn calendar_wheels_center(x: f32, y: f32) -> (f32, f32) {
    (
        x + CALENDAR_WIDTH / 2.0,
        y + HEADER + (WHEELS_CALENDAR_HEIGHT - HEADER) / 2.0,
    )
}

/// Qué hay en el punto (`px`, `py`) del calendario en (`x`, `y`).
pub fn calendar_hit(
    x: f32,
    y: f32,
    props: &CalendarProps<'_>,
    px: f32,
    py: f32,
) -> Option<CalendarHit> {
    let title = Rect {
        x: x + SIDE,
        y,
        width: 190.0,
        height: HEADER,
    };
    if contains(title, px, py) {
        return Some(CalendarHit::Title);
    }
    if props.wheels.is_some() {
        return None;
    }
    match crate::navigation::calendar_hovered(x, y, px, py) {
        Some(NavHalf::Previous) => return Some(CalendarHit::Previous),
        Some(NavHalf::Next) => return Some(CalendarHit::Next),
        None => {}
    }
    let (first, days, _) = month_layout(props.shown, props.monday_first);
    (1..=days)
        .find(|day| {
            let (cx, cy) = day_center(x, y, first, *day);
            (px - cx).abs() < CELL_WIDTH / 2.0 && (py - cy).abs() < CELL_HEIGHT / 2.0
        })
        .map(CalendarHit::Day)
}

/// Punta de flecha girada: 0 grados mira a la derecha, 90 hacia abajo.
fn arrow_icon(center: (f32, f32), side: f32, color: Color, degrees: f32) -> Icon {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let turn = |x: f32, y: f32| (50.0 + x * cos - y * sin, 50.0 + x * sin + y * cos);
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 8.2,
        color,
    };
    let tip = turn(16.0, 0.0);
    let drawing = Drawing {
        shapes: vec![line(turn(-14.0, -30.0), tip), line(tip, turn(-14.0, 30.0))],
    };
    Icon {
        x: center.0 - side / 2.0,
        y: center.1 - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder: color,
        placeholder_radius: 0.0,
    }
}

fn text(center: (f32, f32), content: String, size: f32, is_bold: bool, color: Color) -> Text {
    Text {
        x: center.0,
        center_y: center.1,
        content,
        size,
        is_bold,
        color,
        align: TextAlign::Center,
    }
}

/// Cuánto se desplaza el mes al pasar al otro, en píxeles.
const SLIDE: f32 = 22.0;

/// Colores de una pasada del contenido del mes.
struct Look {
    blue: Color,
    ink: Color,
    muted: Color,
    alpha: f32,
}

/// El calendario con su esquina en (`x`, `y`), sin fondo.
pub fn calendar(
    theme: &Theme,
    drawings: &NavPillIcons,
    x: f32,
    y: f32,
    props: &CalendarProps<'_>,
) -> Parts {
    let mut parts = Parts::default();
    if let Some((month, year, years)) = props.wheels {
        month_content(
            theme,
            (x, y),
            props,
            props.shown,
            (props.opacity, 0.0),
            true,
            &mut parts,
        );
        let (cx, cy) = calendar_wheels_center(x, y);
        let names = month_names();
        let [month_width, year_width] = MONTH_WIDTHS;
        let columns = [
            WheelColumn {
                items: &names,
                wheel: month,
                width: month_width,
            },
            WheelColumn {
                items: years,
                wheel: year,
                width: year_width,
            },
        ];
        let wheels = wheel_columns(theme, cx, cy, &columns);
        parts.wheel = Some(wheels);
        return parts;
    }
    nav_pill(theme, drawings, x, y, props, &mut parts);
    match props.slide {
        Some(slide) => {
            // El mes que se va sale hacia un lado aclarándose y el nuevo llega del otro.
            let direction = if slide.forward { 1.0 } else { -1.0 };
            let progress = slide.progress.clamp(0.0, 1.0);
            // El viejo se aclara pronto y el nuevo llega cuando ya casi no queda nada del otro.
            let out = (progress * 2.5).min(1.0);
            let into = ((progress - 0.3) / 0.7).clamp(0.0, 1.0);
            let leaving = (props.opacity * (1.0 - out), -direction * SLIDE * out);
            let arriving = (props.opacity * into, direction * SLIDE * (1.0 - into));
            month_content(theme, (x, y), props, slide.from, leaving, false, &mut parts);
            month_content(
                theme,
                (x, y),
                props,
                props.shown,
                arriving,
                false,
                &mut parts,
            );
        }
        None => month_content(
            theme,
            (x, y),
            props,
            props.shown,
            (props.opacity, 0.0),
            false,
            &mut parts,
        ),
    }
    parts
}

/// El título, los nombres de la semana y los días de `shown`, con la opacidad y el desplazamiento
/// horizontal `(alpha, dx)`. Con `title_only` (ruedas abiertas) solo va el título.
fn month_content(
    theme: &Theme,
    (x, y): (f32, f32),
    props: &CalendarProps<'_>,
    shown: (u16, u16),
    (alpha, dx): (f32, f32),
    title_only: bool,
    parts: &mut Parts,
) {
    let title_x = x;
    let x = x + dx;
    // Los días y los nombres de la semana siguen el color del texto del tema (claro u oscuro).
    let text_color = theme.settings.row_text;
    let look = Look {
        blue: faded(theme.settings.slider_fill, alpha),
        ink: faded(
            Color {
                alpha: 240,
                ..text_color
            },
            alpha,
        ),
        muted: faded(
            Color {
                alpha: 110,
                ..text_color
            },
            alpha,
        ),
        alpha,
    };
    let Look {
        blue,
        ink,
        muted,
        alpha,
    } = look;
    let (first, days, title) = month_layout(shown, props.monday_first);
    let middle = y + TITLE_Y;
    let open = props.wheels.is_some();
    let after = title_x + SIDE + title_width(&title) + 13.0;
    parts.texts.push(Text {
        align: TextAlign::Left,
        ..text(
            (title_x + SIDE, middle),
            title,
            TITLE_SIZE,
            true,
            if open { blue } else { ink },
        )
    });
    let turn = if open { 90.0 } else { 0.0 };
    parts
        .icons
        .push(arrow_icon((after, middle), 21.0, blue, turn));
    if title_only {
        return;
    }
    let weekdays = if props.monday_first {
        MONDAY_FIRST
    } else {
        SUNDAY_FIRST
    };
    for (column, name) in weekdays.into_iter().enumerate() {
        let center = (x + SIDE + (column as f32 + 0.5) * CELL_WIDTH, y + WEEKDAY_Y);
        parts
            .texts
            .push(text(center, name.to_owned(), WEEKDAY_SIZE, true, muted));
    }
    for day in 1..=days {
        let center = day_center(x, y, first, day);
        let date = (shown.0, shown.1, day);
        let (is_selected, is_today) = (date == props.selected, date == props.today);
        if is_selected {
            // Hoy elegido va relleno; otro día, en un círculo azul claro.
            let tint = if is_today {
                blue
            } else {
                faded(theme.settings.slider_fill, alpha * CIRCLE_STRENGTH)
            };
            parts.panels.push(Panel {
                bounds: Rect {
                    x: center.0 - DAY_CIRCLE / 2.0,
                    y: center.1 - DAY_CIRCLE / 2.0,
                    width: DAY_CIRCLE,
                    height: DAY_CIRCLE,
                },
                corner_radius: DAY_CIRCLE / 2.0,
                border_width: 0.0,
                tint,
                border: tint,
            });
        }
        let color = match (is_selected, is_today) {
            (true, true) => faded(theme.settings.row_text_selected, alpha),
            (true, false) | (false, true) => blue,
            _ => ink,
        };
        let size = if is_selected { SELECTED_SIZE } else { DAY_SIZE };
        parts
            .texts
            .push(text(center, day.to_string(), size, is_selected, color));
    }
}

/// La píldora para pasar de mes, que aparece con el resto.
fn nav_pill(
    theme: &Theme,
    drawings: &NavPillIcons,
    x: f32,
    y: f32,
    props: &CalendarProps<'_>,
    parts: &mut Parts,
) {
    let mut pill = calendar_pill_props(x, y, props.hovered);
    pill.liquid = props.liquid;
    let alpha = props.opacity;
    let fade = |panel: Panel| Panel {
        tint: faded(panel.tint, alpha),
        border: faded(panel.border, alpha),
        ..panel
    };
    parts.panels.push(fade(nav_pill_panel(theme, &pill)));
    parts.panels.push(fade(nav_pill_highlight(theme, &pill)));
    let line = nav_pill_divider(theme, &pill);
    parts.panels.push(fade(Panel {
        bounds: line.bounds,
        corner_radius: 0.0,
        border_width: 0.0,
        tint: line.color,
        border: line.color,
    }));
    if alpha > 0.5 {
        parts.icons.extend(nav_pill_icons(theme, drawings, &pill));
    }
}

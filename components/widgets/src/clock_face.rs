//! La esfera: marcas, números y agujas, dibujadas en un lienzo de 100×100.

use std::f32::consts::TAU;

use dokka_scene::{Color, Drawing, Shape};

const CENTER: f32 = 50.0;

/// Hora que marcan las agujas. Los segundos admiten decimales para que la aguja
/// avance sin saltos.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClockTime {
    /// De 0 a 23.
    pub hour: u16,
    /// De 0 a 59.
    pub minute: u16,
    /// De 0 a 60.
    pub second: f32,
}

impl ClockTime {
    /// Vueltas desde las doce de las agujas de hora, minuto y segundo.
    pub fn turns(self) -> [f32; 3] {
        let second = self.second / 60.0;
        let minute = (f32::from(self.minute) + second) / 60.0;
        let hour = (f32::from(self.hour % 12) + minute) / 12.0;
        [hour, minute, second]
    }
}

/// Colores de una esfera.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dial {
    pub(crate) face: Color,
    pub(crate) ink: Color,
    pub(crate) mark: Color,
    pub(crate) second: Color,
}

fn point(turn: f32, length: f32) -> (f32, f32) {
    let angle = turn * TAU;
    (CENTER + angle.sin() * length, CENTER - angle.cos() * length)
}

fn dot((x, y): (f32, f32), radius: f32, color: Color) -> Shape {
    Shape::Circle {
        x,
        y,
        radius,
        color,
    }
}

/// Aguja que va de `back` por detrás del centro a `length`, con puntas redondas.
fn hand(shapes: &mut Vec<Shape>, turn: f32, (back, length): (f32, f32), width: f32, color: Color) {
    let (from, to) = (point(turn, -back), point(turn, length));
    shapes.push(Shape::Line {
        from,
        to,
        width,
        color,
    });
    shapes.push(dot(from, width / 2.0, color));
    shapes.push(dot(to, width / 2.0, color));
}

/// La esfera con la hora. Con `numbers`, las doce cifras y los minutos; sin
/// ellas, solo las marcas de las horas.
pub(crate) fn face(dial: Dial, time: ClockTime, numbers: bool) -> Drawing {
    let mut shapes = vec![dot((CENTER, CENTER), 50.0, dial.face)];
    for mark in 0..60u8 {
        let hour = mark % 5 == 0;
        if !numbers && !hour {
            continue;
        }
        let turn = f32::from(mark) / 60.0;
        shapes.push(Shape::Line {
            from: point(turn, if numbers { 44.5 } else { 40.0 }),
            to: point(turn, 47.5),
            width: if hour { 1.6 } else { 0.7 },
            color: if hour { dial.ink } else { dial.mark },
        });
    }
    if numbers {
        for number in 1..=12u8 {
            let (x, y) = point(f32::from(number) / 12.0, 35.0);
            shapes.push(Shape::Text {
                text: number.to_string(),
                x,
                y,
                size: 10.5,
                is_bold: true,
                color: dial.ink,
            });
        }
    }
    let [hour, minute, second] = time.turns();
    hand(&mut shapes, hour, (0.0, 23.0), 4.6, dial.ink);
    hand(&mut shapes, minute, (0.0, 38.0), 3.2, dial.ink);
    shapes.push(dot((CENTER, CENTER), 3.6, dial.ink));
    hand(&mut shapes, second, (9.0, 43.0), 1.2, dial.second);
    shapes.push(dot((CENTER, CENTER), 2.2, dial.second));
    Drawing { shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_o_clock_points_right() {
        let time = ClockTime {
            hour: 15,
            minute: 0,
            second: 0.0,
        };
        assert_eq!(time.turns(), [0.25, 0.0, 0.0]);
    }
}

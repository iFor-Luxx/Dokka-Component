//! La ficha de un campo de destinatarios, como en Mail: azul claro, con una
//! flechita, y azul intenso al seleccionarla. Medida de la imagen de la guía de
//! Apple ("Token fields").

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

pub const TOKEN_HEIGHT: f32 = 20.0;
/// Hueco entre dos fichas.
pub const TOKEN_GAP: f32 = 7.0;
const PADDING: f32 = 5.0;
const RADIUS: f32 = 3.0;
const CHEVRON: f32 = 12.0;
const TEXT_SIZE: f32 = 13.0;

/// Una ficha dibujada; `chevron` es el centro de su flechita.
#[derive(Debug, Clone)]
pub struct Token {
    pub panel: Panel,
    pub text: Text,
    pub chevron: (f32, f32),
}

/// Ancho de una ficha cuyo texto (a 13) mide `text_width`.
pub fn token_width(text_width: f32) -> f32 {
    (PADDING * 2.0 + text_width + CHEVRON).ceil()
}

/// La ficha en `bounds`.
pub fn token(bounds: Rect, label: &str, selected: bool, dark: bool) -> Token {
    let tint = match (selected, dark) {
        (true, _) => Color::rgba(0, 136, 255, 255),
        (false, false) => Color::rgba(190, 219, 255, 255),
        (false, true) => Color::rgba(38, 76, 122, 255),
    };
    let ink = if selected || dark {
        Color::rgba(255, 255, 255, 255)
    } else {
        Color::rgba(20, 20, 22, 255)
    };
    let middle = bounds.y + bounds.height / 2.0;
    Token {
        panel: Panel {
            bounds,
            corner_radius: RADIUS,
            border_width: 0.0,
            tint,
            border: tint,
        },
        text: Text {
            x: bounds.x + PADDING,
            center_y: middle,
            content: label.to_owned(),
            size: TEXT_SIZE,
            is_bold: false,
            color: ink,
            align: TextAlign::Left,
        },
        chevron: (bounds.x + bounds.width - PADDING - 4.0, middle),
    }
}

/// Las fichas de un campo y lo que se está escribiendo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenList {
    pub items: Vec<String>,
    pub selected: Option<usize>,
    pub typing: String,
}

impl TokenList {
    /// Una tecla, con el nombre que le da el sistema. Enter o la coma
    /// convierten lo escrito en ficha; Borrar o Suprimir quitan la
    /// seleccionada y, sin selección, eligen primero la última. `true` si
    /// algo cambió.
    pub fn key(&mut self, key: &str) -> bool {
        match key {
            "Enter" | "," => {
                let name = self.typing.trim().to_owned();
                if name.is_empty() {
                    return false;
                }
                self.items.push(name);
                self.typing.clear();
                self.selected = None;
            }
            "Backspace" | "Delete" => {
                if self.typing.pop().is_some() {
                    return true;
                }
                match self.selected {
                    Some(at) if at < self.items.len() => {
                        self.items.remove(at);
                        self.selected = None;
                    }
                    _ if !self.items.is_empty() => self.selected = Some(self.items.len() - 1),
                    _ => return false,
                }
            }
            "ArrowLeft" => {
                let last = self.items.len().saturating_sub(1);
                self.selected = Some(self.selected.map_or(last, |at| at.saturating_sub(1)));
                self.selected = self.selected.filter(|_| !self.items.is_empty());
            }
            "ArrowRight" => {
                self.selected = self
                    .selected
                    .map(|at| at + 1)
                    .filter(|at| *at < self.items.len());
            }
            "Escape" => self.selected = None,
            _ => {
                let mut letters = key.chars();
                let (Some(letter), None) = (letters.next(), letters.next()) else {
                    return false;
                };
                self.typing.push(letter);
                self.selected = None;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_makes_tokens_and_deleting_selects_first() {
        let mut list = TokenList::default();
        for key in ["A", "n", "a", "Enter"] {
            list.key(key);
        }
        assert_eq!(list.items, ["Ana"]);
        list.key("Backspace");
        assert_eq!(list.selected, Some(0));
        list.key("Backspace");
        assert!(list.items.is_empty());
        assert!(!list.key("Backspace"));
        assert!(!list.key("Shift"));
    }
}

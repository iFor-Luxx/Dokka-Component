/// Lo escrito, dónde está el cursor y qué está seleccionado. Las posiciones
/// cuentan caracteres, no bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextEdit {
    text: String,
    caret: usize,
    /// El otro extremo de la selección; igual a `caret` si no hay.
    anchor: usize,
}

impl TextEdit {
    /// Con un texto inicial y el cursor al final.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let end = text.chars().count();
        Self {
            text,
            caret: end,
            anchor: end,
        }
    }

    /// Lo escrito.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Posición del cursor.
    pub fn caret(&self) -> usize {
        self.caret
    }

    /// Inicio y fin de la selección, si la hay.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let (from, to) = (self.caret.min(self.anchor), self.caret.max(self.anchor));
        (from != to).then_some((from, to))
    }

    fn length(&self) -> usize {
        self.text.chars().count()
    }

    fn byte(&self, index: usize) -> usize {
        self.text
            .char_indices()
            .nth(index)
            .map_or(self.text.len(), |(at, _)| at)
    }

    fn replace(&mut self, from: usize, to: usize, with: &str) {
        let range = self.byte(from)..self.byte(to);
        self.text.replace_range(range, with);
        self.caret = from + with.chars().count();
        self.anchor = self.caret;
    }

    /// Escribe donde está el cursor, sustituyendo lo seleccionado.
    pub fn insert(&mut self, text: &str) {
        let (from, to) = self.selection().unwrap_or((self.caret, self.caret));
        self.replace(from, to, text);
    }

    /// La tecla de retroceso.
    pub fn backspace(&mut self) {
        match self.selection() {
            Some((from, to)) => self.replace(from, to, ""),
            None if self.caret > 0 => self.replace(self.caret - 1, self.caret, ""),
            None => {}
        }
    }

    /// La tecla de suprimir.
    pub fn delete(&mut self) {
        match self.selection() {
            Some((from, to)) => self.replace(from, to, ""),
            None if self.caret < self.length() => self.replace(self.caret, self.caret + 1, ""),
            None => {}
        }
    }

    /// Lleva el cursor a `index`; con `extend`, seleccionando desde donde estaba.
    pub fn place(&mut self, index: usize, extend: bool) {
        self.caret = index.min(self.length());
        if !extend {
            self.anchor = self.caret;
        }
    }

    /// Flecha izquierda. Sin `extend`, una selección se recoge a su inicio.
    pub fn left(&mut self, extend: bool) {
        match self.selection() {
            Some((from, _)) if !extend => self.place(from, false),
            _ => self.place(self.caret.saturating_sub(1), extend),
        }
    }

    /// Flecha derecha. Sin `extend`, una selección se recoge a su final.
    pub fn right(&mut self, extend: bool) {
        match self.selection() {
            Some((_, to)) if !extend => self.place(to, false),
            _ => self.place(self.caret + 1, extend),
        }
    }

    /// Al principio.
    pub fn home(&mut self, extend: bool) {
        self.place(0, extend);
    }

    /// Al final.
    pub fn end(&mut self, extend: bool) {
        self.place(self.length(), extend);
    }

    /// Selecciona todo.
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.length();
    }

    /// Borra todo.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_edits_text_with_accents() {
        let mut edit = TextEdit::new("año");
        edit.left(false);
        edit.backspace();
        assert_eq!(edit.text(), "ao");
        edit.insert("ñ");
        assert_eq!((edit.text(), edit.caret()), ("año", 2));
    }

    #[test]
    fn typing_replaces_the_selection() {
        let mut edit = TextEdit::new("hola");
        edit.select_all();
        edit.insert("x");
        assert_eq!((edit.text(), edit.selection()), ("x", None));
    }

    #[test]
    fn the_arrows_collapse_the_selection() {
        let mut edit = TextEdit::new("hola");
        edit.left(true);
        edit.left(true);
        assert_eq!(edit.selection(), Some((2, 4)));
        edit.left(false);
        assert_eq!((edit.caret(), edit.selection()), (2, None));
    }
}

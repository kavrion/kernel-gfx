//! A small multi-line ASCII text editor widget.
//!
//! The editor owns a `Vec` of byte lines and a cursor `(row, column)`. It is
//! UI-independent: the caller feeds printable bytes, newlines and the cursor
//! actions, then renders into a window client surface.

use alloc::vec;
use alloc::vec::Vec;

use crate::font::{GLYPH_HEIGHT, GLYPH_WIDTH};
use crate::rect::Rect;

use super::surface::{Color, Surface};
use super::text_draw::draw_text_unwrapped;

/// A multi-line editor with one cursor.
#[derive(Clone, Debug)]
pub struct Editor {
    lines: Vec<Vec<u8>>,
    cursor_row: usize,
    cursor_col: usize,
    cursor_visible: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor {
    /// Creates an editor with a single empty line.
    pub fn new() -> Self {
        Self {
            lines: vec![Vec::new()],
            cursor_row: 0,
            cursor_col: 0,
            cursor_visible: true,
        }
    }

    /// Number of lines.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Cursor as `(row, column)`.
    pub const fn cursor(&self) -> (usize, usize) {
        (self.cursor_row, self.cursor_col)
    }

    pub const fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    pub const fn set_cursor_visible(&mut self, visible: bool) {
        self.cursor_visible = visible;
    }

    /// All lines in order.
    pub fn lines(&self) -> &[Vec<u8>] {
        &self.lines
    }

    /// One line, or `None` when `row` is out of range.
    pub fn line(&self, row: usize) -> Option<&[u8]> {
        self.lines.get(row).map(Vec::as_slice)
    }

    /// Current line as a byte slice.
    pub fn current_line(&self) -> &[u8] {
        self.lines.get(self.cursor_row).map_or(&[], Vec::as_slice)
    }

    /// Inserts a printable ASCII byte at the cursor.
    ///
    /// Returns `false` for non-printable bytes; use [`Self::insert_newline`]
    /// for line breaks.
    pub fn insert_byte(&mut self, byte: u8) -> bool {
        if !(b' '..=b'~').contains(&byte) {
            return false;
        }
        let row = self.cursor_row;
        let column = self.cursor_col;
        let Some(line) = self.lines.get_mut(row) else {
            return false;
        };
        if column > line.len() {
            return false;
        }
        line.insert(column, byte);
        self.cursor_col = column.saturating_add(1);
        true
    }

    /// Inserts one `char`, mapping non-ASCII to `?`.
    pub fn insert_char(&mut self, character: char) {
        match character {
            '\n' => self.insert_newline(),
            '\t' => {
                for _ in 0..4 {
                    self.insert_byte(b' ');
                }
            }
            '\r' => {}
            _ if character.is_ascii() && (b' '..=b'~').contains(&(character as u8)) => {
                self.insert_byte(character as u8);
            }
            _ => {
                self.insert_byte(b'?');
            }
        }
    }

    /// Inserts a string, interpreting newlines and tabs.
    pub fn insert_str(&mut self, text: &str) {
        for character in text.chars() {
            self.insert_char(character);
        }
    }

    /// Splits the current line at the cursor.
    pub fn insert_newline(&mut self) {
        let row = self.cursor_row;
        let column = self.cursor_col;
        let Some(line) = self.lines.get_mut(row) else {
            return;
        };
        if column > line.len() {
            return;
        }
        let tail = line.split_off(column);
        self.lines.insert(row + 1, tail);
        self.cursor_row = row + 1;
        self.cursor_col = 0;
    }

    /// Alias for [`Self::insert_newline`].
    pub fn newline(&mut self) {
        self.insert_newline();
    }

    /// Deletes the byte at the cursor, or joins the next line when at EOL.
    pub fn delete(&mut self) -> bool {
        let row = self.cursor_row;
        let column = self.cursor_col;
        let Some(line) = self.lines.get_mut(row) else {
            return false;
        };
        if column < line.len() {
            line.remove(column);
            return true;
        }
        if row + 1 >= self.lines.len() {
            return false;
        }
        let next = self.lines.remove(row + 1);
        if let Some(line) = self.lines.get_mut(row) {
            line.extend_from_slice(&next);
        }
        true
    }

    /// Deletes the byte before the cursor, or joins with the previous line.
    pub fn backspace(&mut self) -> bool {
        if self.cursor_col > 0 {
            let row = self.cursor_row;
            let column = self.cursor_col - 1;
            let Some(line) = self.lines.get_mut(row) else {
                return false;
            };
            if column < line.len() {
                line.remove(column);
                self.cursor_col = column;
                return true;
            }
            return false;
        }
        if self.cursor_row == 0 {
            return false;
        }
        let row = self.cursor_row;
        let current = self.lines.remove(row);
        let previous = self.lines.get_mut(row - 1);
        let Some(previous) = previous else {
            return false;
        };
        let column = previous.len();
        previous.extend_from_slice(&current);
        self.cursor_row = row - 1;
        self.cursor_col = column;
        true
    }

    /// Moves the cursor one byte left, crossing to the previous line end.
    pub fn left(&mut self) -> bool {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
            return true;
        }
        if self.cursor_row == 0 {
            return false;
        }
        self.cursor_row -= 1;
        self.cursor_col = self.lines.get(self.cursor_row).map_or(0, Vec::len);
        true
    }

    /// Moves the cursor one byte right, crossing to the next line start.
    pub fn right(&mut self) -> bool {
        let row_len = self.lines.get(self.cursor_row).map_or(0, Vec::len);
        if self.cursor_col < row_len {
            self.cursor_col += 1;
            return true;
        }
        if self.cursor_row + 1 >= self.lines.len() {
            return false;
        }
        self.cursor_row += 1;
        self.cursor_col = 0;
        true
    }

    /// Moves one line up, clamping the column to that line.
    pub fn up(&mut self) -> bool {
        if self.cursor_row == 0 {
            return false;
        }
        self.cursor_row -= 1;
        let len = self.lines.get(self.cursor_row).map_or(0, Vec::len);
        self.cursor_col = self.cursor_col.min(len);
        true
    }

    /// Moves one line down, clamping the column to that line.
    pub fn down(&mut self) -> bool {
        if self.cursor_row + 1 >= self.lines.len() {
            return false;
        }
        self.cursor_row += 1;
        let len = self.lines.get(self.cursor_row).map_or(0, Vec::len);
        self.cursor_col = self.cursor_col.min(len);
        true
    }

    /// Moves to the start of the current line.
    pub fn home(&mut self) {
        self.cursor_col = 0;
    }

    /// Moves to the end of the current line.
    pub fn end(&mut self) {
        self.cursor_col = self.lines.get(self.cursor_row).map_or(0, Vec::len);
    }

    /// Clears all text and resets the cursor.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.lines.push(Vec::new());
        self.cursor_row = 0;
        self.cursor_col = 0;
    }

    /// Renders visible lines and the cursor block into a client surface.
    ///
    /// The view scrolls so the cursor line is always visible. Returns the
    /// number of lines that intersected the surface.
    pub fn render(
        &self,
        surface: &mut Surface,
        foreground: Color,
        background: Color,
        cursor: Color,
    ) -> u32 {
        surface.fill(background);
        let clip = surface.bounds();
        let visible = (surface.height() / GLYPH_HEIGHT) as usize;
        if visible == 0 {
            return 0;
        }
        let start = if self.cursor_row >= visible {
            self.cursor_row + 1 - visible
        } else {
            0
        };
        let end = self.lines.len().min(start.saturating_add(visible));
        let mut drawn = 0;
        for row in start..end {
            let Some(line) = self.lines.get(row) else {
                continue;
            };
            if line.is_empty() {
                continue;
            }
            let text = core::str::from_utf8(line).unwrap_or("?");
            let y = ((row - start) as i32).saturating_mul(GLYPH_HEIGHT as i32);
            drawn += draw_text_unwrapped(surface, 0, y, clip, text, foreground, background);
        }
        if self.cursor_visible && self.cursor_row >= start && self.cursor_row < end {
            let x = (self.cursor_col as i32).saturating_mul(GLYPH_WIDTH as i32);
            let y = ((self.cursor_row - start) as i32).saturating_mul(GLYPH_HEIGHT as i32);
            surface.fill_rect(Rect::new(x, y, GLYPH_WIDTH, GLYPH_HEIGHT), cursor);
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(editor: &Editor, row: usize) -> &[u8] {
        editor.line(row).unwrap_or(&[])
    }

    #[test]
    fn insert_and_move() {
        let mut editor = Editor::new();
        editor.insert_str("abc");
        assert_eq!(editor.cursor(), (0, 3));
        assert!(editor.left());
        assert_eq!(editor.cursor(), (0, 2));
        assert!(editor.insert_byte(b'X'));
        assert_eq!(text(&editor, 0), b"abXc");
        assert!(editor.backspace());
        assert_eq!(text(&editor, 0), b"abc");
        assert_eq!(editor.cursor(), (0, 2));
    }

    #[test]
    fn delete_at_cursor_and_join() {
        let mut editor = Editor::new();
        editor.insert_str("abc");
        editor.home();
        assert!(editor.delete());
        assert_eq!(text(&editor, 0), b"bc");
        editor.end();
        editor.insert_newline();
        editor.insert_str("de");
        assert_eq!(editor.line_count(), 2);
        editor.home();
        editor.up();
        editor.end();
        assert!(editor.delete());
        assert_eq!(editor.line_count(), 1);
        assert_eq!(text(&editor, 0), b"bcde");
    }

    #[test]
    fn newline_splits_and_up_down_clamp() {
        let mut editor = Editor::new();
        editor.insert_str("abcd");
        editor.left();
        editor.left();
        editor.insert_newline();
        assert_eq!(editor.cursor(), (1, 0));
        assert_eq!(text(&editor, 0), b"ab");
        assert_eq!(text(&editor, 1), b"cd");
        editor.end();
        assert_eq!(editor.cursor(), (1, 2));
        assert!(editor.up());
        assert_eq!(editor.cursor(), (0, 2));
        assert!(!editor.up());
        assert!(editor.down());
        assert_eq!(editor.cursor(), (1, 2));
        assert!(!editor.down());
    }

    #[test]
    fn render_draws_text_and_cursor() {
        let mut editor = Editor::new();
        editor.insert_str("A");
        let mut surface = Surface::new(16, 16);
        let drawn = editor.render(&mut surface, 1, 0, 2);
        assert_eq!(drawn, 1);
        assert_eq!(surface.pixel(2, 2), Some(1));
        assert_eq!(surface.pixel(9, 0), Some(2));
    }
}

//! A small terminal widget with a bounded scrollback ring.
//!
//! [`Terminal`] stores an ASCII cell grid, a bounded history of lines that
//! scrolled off the top, a cursor cell and an optional prompt. Input bytes are
//! echoed directly: CR, LF, backspace, tab and printable ASCII are supported.
//! Rendering uses the embedded 8x16 font through `draw_text`; the widget never
//! performs a kernel call or reads a clock.

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use crate::font::{GLYPH_HEIGHT, GLYPH_WIDTH};
use crate::rect::Rect;

use super::surface::{Color, Surface};
use super::text_draw::draw_text;

/// Default maximum number of lines kept above the visible grid.
pub const DEFAULT_SCROLLBACK_LINES: usize = 128;
/// Horizontal tab stop interval in cells.
pub const TERMINAL_TAB_WIDTH: u32 = 8;

/// A bounded terminal screen plus scrollback history.
#[derive(Clone, Debug)]
pub struct Terminal {
    columns: u32,
    rows: u32,
    cells: Vec<u8>,
    scrollback: VecDeque<Vec<u8>>,
    scrollback_limit: usize,
    cursor_col: u32,
    cursor_row: u32,
    pending_wrap: bool,
    cursor_visible: bool,
    prompt: Vec<u8>,
}

impl Terminal {
    /// Creates an empty terminal. Both dimensions are clamped to at least one
    /// cell.
    pub fn new(columns: u32, rows: u32) -> Self {
        let columns = columns.max(1);
        let rows = rows.max(1);
        Self {
            columns,
            rows,
            cells: vec![b' '; (columns as usize).saturating_mul(rows as usize)],
            scrollback: VecDeque::new(),
            scrollback_limit: DEFAULT_SCROLLBACK_LINES,
            cursor_col: 0,
            cursor_row: 0,
            pending_wrap: false,
            cursor_visible: true,
            prompt: Vec::new(),
        }
    }

    /// Creates a terminal and writes `prompt` on the first line.
    pub fn with_prompt(columns: u32, rows: u32, prompt: &str) -> Self {
        let mut terminal = Self::new(columns, rows);
        terminal.set_prompt(prompt);
        terminal.write_prompt();
        terminal
    }

    pub const fn columns(&self) -> u32 {
        self.columns
    }

    pub const fn rows(&self) -> u32 {
        self.rows
    }

    /// Cursor position as `(column, row)`, both zero-based.
    pub const fn cursor(&self) -> (u32, u32) {
        (self.cursor_col, self.cursor_row)
    }

    pub const fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    pub const fn set_cursor_visible(&mut self, visible: bool) {
        self.cursor_visible = visible;
    }

    /// The prompt bytes (empty when no prompt is configured).
    pub fn prompt(&self) -> &[u8] {
        &self.prompt
    }

    /// Replaces the prompt used for the next line. It takes effect on
    /// [`Self::reset`], after a line feed, or when [`Self::write_prompt`] is
    /// called explicitly.
    pub fn set_prompt(&mut self, prompt: &str) {
        self.prompt.clear();
        self.prompt.extend(prompt.bytes().map(sanitize));
    }

    /// Number of lines currently kept in scrollback.
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// Maximum number of scrollback lines.
    pub const fn scrollback_limit(&self) -> usize {
        self.scrollback_limit
    }

    /// Changes the scrollback bound, dropping the oldest lines.
    pub fn set_scrollback_limit(&mut self, limit: usize) {
        self.scrollback_limit = limit;
        while self.scrollback.len() > self.scrollback_limit {
            self.scrollback.pop_front();
        }
    }

    /// One scrollback line by index (0 is the oldest retained line).
    pub fn scrollback_line(&self, index: usize) -> Option<&[u8]> {
        self.scrollback.get(index).map(Vec::as_slice)
    }

    /// One visible row.
    pub fn row(&self, row: u32) -> Option<&[u8]> {
        if row >= self.rows {
            return None;
        }
        let start = self.index(0, row);
        let end = start.saturating_add(self.columns as usize);
        self.cells.get(start..end)
    }

    /// One visible cell.
    pub fn cell(&self, column: u32, row: u32) -> Option<u8> {
        if column >= self.columns || row >= self.rows {
            return None;
        }
        self.cells.get(self.index(column, row)).copied()
    }

    /// Applies a byte string exactly as if it came from the keyboard.
    pub fn feed(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.put_byte(byte);
        }
    }

    /// Convenience wrapper for UTF-8 input; non-ASCII bytes are ignored.
    pub fn feed_str(&mut self, text: &str) {
        self.feed(text.as_bytes());
    }

    /// Processes one input byte.
    pub fn put_byte(&mut self, byte: u8) {
        match byte {
            b'\r' => {
                self.cursor_col = 0;
                self.pending_wrap = false;
                if !self.prompt.is_empty() {
                    self.write_prompt();
                }
            }
            b'\n' => self.line_feed(true),
            0x08 | 0x7f => self.backspace(),
            b'\t' => self.tab(),
            0x20..=0x7e => self.put_printable(byte),
            _ => {}
        }
    }

    /// Clears the visible grid and rewrites the prompt; scrollback is kept.
    pub fn clear_screen(&mut self) {
        self.cells.fill(b' ');
        self.cursor_col = 0;
        self.cursor_row = 0;
        self.pending_wrap = false;
        self.write_prompt();
    }

    /// Clears the visible grid and the scrollback history.
    pub fn reset(&mut self) {
        self.scrollback.clear();
        self.clear_screen();
    }

    /// Drops the scrollback history without touching the visible screen.
    pub fn clear_scrollback(&mut self) {
        self.scrollback.clear();
    }

    /// Writes the configured prompt at the current cursor row and moves the
    /// cursor after it. The row is not cleared.
    pub fn write_prompt(&mut self) {
        if self.prompt.is_empty() {
            return;
        }
        self.pending_wrap = false;
        let mut column = 0;
        for &byte in &self.prompt {
            if column >= self.columns {
                break;
            }
            let index = self.index(column, self.cursor_row);
            if let Some(slot) = self.cells.get_mut(index) {
                *slot = sanitize(byte);
            }
            column += 1;
        }
        if column >= self.columns {
            self.cursor_col = self.columns - 1;
            self.pending_wrap = true;
        } else {
            self.cursor_col = column;
        }
    }

    /// Draws the visible grid and the cursor cell into a client surface.
    ///
    /// The surface is cleared to `background` first. Returns the number of
    /// glyph cells drawn.
    pub fn render(
        &self,
        surface: &mut Surface,
        foreground: Color,
        background: Color,
        cursor: Color,
    ) -> u32 {
        surface.fill(background);
        let mut drawn = 0;
        for row in 0..self.rows {
            let Some(cells) = self.row(row) else {
                continue;
            };
            let end = cells
                .iter()
                .rposition(|&byte| byte != b' ')
                .map_or(0, |last| last + 1);
            if end == 0 {
                continue;
            }
            let text = core::str::from_utf8(&cells[..end]).unwrap_or("?");
            let y = (row as i32).saturating_mul(GLYPH_HEIGHT as i32);
            let row_clip = Rect::new(0, y, surface.width(), GLYPH_HEIGHT);
            drawn += draw_text(surface, 0, y, row_clip, text, foreground, background);
        }
        if self.cursor_visible {
            let x = (self.cursor_col as i32).saturating_mul(GLYPH_WIDTH as i32);
            let y = (self.cursor_row as i32).saturating_mul(GLYPH_HEIGHT as i32);
            surface.fill_rect(Rect::new(x, y, GLYPH_WIDTH, GLYPH_HEIGHT), cursor);
        }
        drawn
    }

    fn index(&self, column: u32, row: u32) -> usize {
        (row as usize)
            .saturating_mul(self.columns as usize)
            .saturating_add(column as usize)
    }

    fn put_printable(&mut self, byte: u8) {
        if self.pending_wrap {
            self.line_feed(false);
        }
        let index = self.index(self.cursor_col, self.cursor_row);
        if let Some(slot) = self.cells.get_mut(index) {
            *slot = byte;
        }
        if self.cursor_col + 1 < self.columns {
            self.cursor_col += 1;
        } else {
            self.pending_wrap = true;
        }
    }

    fn backspace(&mut self) {
        self.pending_wrap = false;
        if self.cursor_col == 0 {
            return;
        }
        self.cursor_col -= 1;
        let index = self.index(self.cursor_col, self.cursor_row);
        if let Some(slot) = self.cells.get_mut(index) {
            *slot = b' ';
        }
    }

    fn tab(&mut self) {
        if self.pending_wrap {
            self.line_feed(false);
        }
        let stop = (self.cursor_col / TERMINAL_TAB_WIDTH + 1) * TERMINAL_TAB_WIDTH;
        if stop < self.columns {
            while self.cursor_col < stop {
                let index = self.index(self.cursor_col, self.cursor_row);
                if let Some(slot) = self.cells.get_mut(index) {
                    *slot = b' ';
                }
                self.cursor_col += 1;
            }
        } else {
            while self.cursor_col < self.columns {
                let index = self.index(self.cursor_col, self.cursor_row);
                if let Some(slot) = self.cells.get_mut(index) {
                    *slot = b' ';
                }
                self.cursor_col += 1;
            }
            self.cursor_col = self.columns - 1;
            self.pending_wrap = true;
        }
    }

    fn line_feed(&mut self, prompt_next: bool) {
        self.pending_wrap = false;
        self.cursor_col = 0;
        if self.cursor_row + 1 < self.rows {
            self.cursor_row += 1;
        } else {
            self.scroll_up();
            self.cursor_row = self.rows - 1;
        }
        let start = self.index(0, self.cursor_row);
        let end = start.saturating_add(self.columns as usize);
        if let Some(line) = self.cells.get_mut(start..end) {
            line.fill(b' ');
        }
        if prompt_next {
            self.write_prompt();
        }
    }

    fn scroll_up(&mut self) {
        if self.scrollback_limit > 0 {
            let end = self.columns as usize;
            if let Some(top) = self.cells.get(..end) {
                self.scrollback.push_back(top.to_vec());
            }
            while self.scrollback.len() > self.scrollback_limit {
                self.scrollback.pop_front();
            }
        }
        let row_bytes = self.columns as usize;
        let active = self.cells.len();
        if active > row_bytes {
            self.cells.copy_within(row_bytes..active, 0);
        }
        let last = active.saturating_sub(row_bytes);
        if let Some(line) = self.cells.get_mut(last..) {
            line.fill(b' ');
        }
    }
}

fn sanitize(byte: u8) -> u8 {
    if (b' '..=b'~').contains(&byte) {
        byte
    } else {
        b'?'
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_text(terminal: &Terminal, row: u32) -> &[u8] {
        terminal.row(row).unwrap_or(&[])
    }

    #[test]
    fn scrollback_keeps_scrolled_lines() {
        let mut terminal = Terminal::new(4, 2);
        terminal.feed(b"a\r\nb\r\nc");
        assert_eq!(terminal.scrollback_len(), 1);
        assert_eq!(terminal.scrollback_line(0), Some(&b"a   "[..]));
        assert_eq!(terminal.cell(0, 0), Some(b'b'));
        assert_eq!(terminal.cell(0, 1), Some(b'c'));
        assert_eq!(terminal.cursor(), (1, 1));
    }

    #[test]
    fn scrollback_is_bounded() {
        let mut terminal = Terminal::new(2, 1);
        terminal.set_scrollback_limit(2);
        terminal.feed(b"a\r\nb\r\nc\r\nd");
        assert_eq!(terminal.scrollback_len(), 2);
        assert_eq!(terminal.scrollback_line(0), Some(&b"b "[..]));
        assert_eq!(terminal.scrollback_line(1), Some(&b"c "[..]));
    }

    #[test]
    fn wrap_and_backspace() {
        let mut terminal = Terminal::new(3, 2);
        terminal.feed(b"abcd");
        assert_eq!(line_text(&terminal, 0), b"abc");
        assert_eq!(line_text(&terminal, 1), b"d  ");
        assert_eq!(terminal.cursor(), (1, 1));
        terminal.feed(b"\x08\x08x");
        assert_eq!(line_text(&terminal, 1), b"x  ");
    }

    #[test]
    fn prompt_is_rewritten_after_line_feed() {
        let mut terminal = Terminal::with_prompt(8, 2, "$ ");
        terminal.feed(b"hi\n");
        assert_eq!(line_text(&terminal, 0), b"$ hi    ");
        assert_eq!(line_text(&terminal, 1), b"$       ");
        assert_eq!(terminal.cursor(), (2, 1));
    }

    #[test]
    fn render_uses_font_and_cursor_cell() {
        let mut terminal = Terminal::new(2, 1);
        terminal.feed(b"A");
        let mut surface = Surface::new(16, 16);
        let drawn = terminal.render(&mut surface, 1, 0, 2);
        assert_eq!(drawn, 1);
        assert_eq!(surface.pixel(2, 2), Some(1));
        assert_eq!(surface.pixel(3, 2), Some(1));
        assert_eq!(surface.pixel(8, 0), Some(2));
    }
}

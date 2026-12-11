//! A tiny status panel that renders caller-supplied counter lines.
//!
//! The widget performs no kernel call and reads no clock. A userland
//! compositor formats strings such as `"cpu 12%"`, `"mem 3.1 GiB"` or
//! `"uptime 2h14m"` and hands them to [`Monitor::set_line`] each frame.

use alloc::string::String;
use alloc::vec::Vec;

use crate::font::GLYPH_HEIGHT;

use super::surface::{Color, Surface};
use super::text_draw::draw_text_unwrapped;

/// Default number of counter lines.
pub const DEFAULT_MONITOR_LINES: usize = 8;

/// A bounded list of text lines rendered as a small panel.
#[derive(Clone, Debug)]
pub struct Monitor {
    lines: Vec<String>,
    capacity: usize,
}

impl Default for Monitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Monitor {
    /// Creates an empty panel with [`DEFAULT_MONITOR_LINES`] slots.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_MONITOR_LINES)
    }

    /// Creates an empty panel with an explicit number of slots.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            lines: Vec::with_capacity(capacity.min(64)),
            capacity,
        }
    }

    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Replaces line `index`; intermediate slots are created empty.
    ///
    /// Returns `false` when `index` is outside the capacity.
    pub fn set_line(&mut self, index: usize, value: &str) -> bool {
        if index >= self.capacity {
            return false;
        }
        while self.lines.len() <= index {
            self.lines.push(String::new());
        }
        let Some(line) = self.lines.get_mut(index) else {
            return false;
        };
        line.clear();
        line.push_str(value);
        true
    }

    /// Appends a line while capacity allows.
    pub fn push_line(&mut self, value: &str) -> bool {
        if self.lines.len() >= self.capacity {
            return false;
        }
        self.lines.push(String::from(value));
        true
    }

    /// Replaces all lines with up to `capacity` entries from `lines`.
    pub fn set_lines(&mut self, lines: &[&str]) {
        self.lines.clear();
        for line in lines.iter().take(self.capacity) {
            self.lines.push(String::from(*line));
        }
    }

    /// One line, or `None` when it is not set.
    pub fn line(&self, index: usize) -> Option<&str> {
        self.lines.get(index).map(String::as_str)
    }

    /// Clears every line, keeping the capacity.
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    /// Renders the lines at a small padding from the surface origin.
    ///
    /// The surface is cleared to `background` first. Returns the number of
    /// glyph cells drawn.
    pub fn render(&self, surface: &mut Surface, foreground: Color, background: Color) -> u32 {
        surface.fill(background);
        let clip = surface.bounds();
        let mut drawn = 0;
        for (row, line) in self.lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let y = 4 + (row as i32).saturating_mul(GLYPH_HEIGHT as i32);
            drawn += draw_text_unwrapped(surface, 4, y, clip, line, foreground, background);
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_bounded_and_replaced() {
        let mut monitor = Monitor::with_capacity(2);
        assert!(monitor.set_line(0, "cpu 12%"));
        assert!(monitor.set_line(1, "mem 3.1 GiB"));
        assert!(!monitor.set_line(2, "uptime 2h"));
        assert_eq!(monitor.line(0), Some("cpu 12%"));
        assert!(!monitor.push_line("extra"));
        monitor.set_lines(&["cpu 1%", "mem 2 GiB", "uptime 1m"]);
        assert_eq!(monitor.len(), 2);
        monitor.clear();
        assert!(monitor.is_empty());
    }

    #[test]
    fn render_draws_counter_text() {
        let mut monitor = Monitor::new();
        assert!(monitor.set_line(0, "C"));
        let mut surface = Surface::new(24, 32);
        let drawn = monitor.render(&mut surface, 1, 0);
        assert_eq!(drawn, 1);
        // 'C' row 2 is 0x3c; origin is (4, 4).
        assert_eq!(surface.pixel(6, 6), Some(1));
        assert_eq!(surface.pixel(7, 6), Some(1));
        assert_eq!(surface.pixel(4, 4), Some(0));
    }
}

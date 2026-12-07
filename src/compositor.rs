//! Software compositor primitives: surfaces, windows and damage tracking.

use alloc::vec;
use alloc::vec::Vec;

use crate::damage::{DamageList, DamageTracker};
use crate::rect::Rect;

/// 32-bit pixel (format is defined by the backend).
pub type Color = u32;

/// A CPU-drawn surface.
#[derive(Clone, Debug)]
pub struct Surface {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Surface {
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            pixels: vec![0; len],
        }
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    pub fn fill(&mut self, color: Color) {
        self.pixels.fill(color);
    }

    pub fn put_pixel(&mut self, x: u32, y: u32, color: Color) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let index = (y as usize) * (self.width as usize) + (x as usize);
        self.pixels[index] = color;
        true
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y as usize) * (self.width as usize) + (x as usize);
        self.pixels.get(index).copied()
    }
}

/// A visible window.
#[derive(Clone, Debug)]
pub struct Window {
    pub id: u32,
    pub rect: Rect,
    pub surface: Surface,
    pub visible: bool,
}

impl Window {
    pub fn new(id: u32, rect: Rect) -> Self {
        Self {
            id,
            rect,
            surface: Surface::new(rect.w, rect.h),
            visible: true,
        }
    }
}

/// Software compositor: composes windows into a destination buffer.
pub struct Compositor {
    width: u32,
    height: u32,
    windows: Vec<Window>,
    damage: DamageTracker,
}

impl Compositor {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            windows: Vec::new(),
            damage: DamageTracker::new(),
        }
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn windows(&self) -> &[Window] {
        &self.windows
    }

    fn screen_rect(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    fn clip(&self, rect: Rect) -> Rect {
        rect.intersect(self.screen_rect())
            .unwrap_or(Rect::new(0, 0, 0, 0))
    }

    pub fn add_window(&mut self, window: Window) -> usize {
        self.damage.add(self.clip(window.rect));
        self.windows.push(window);
        self.windows.len() - 1
    }

    pub fn window_mut(&mut self, id: u32) -> Option<&mut Window> {
        let index = self.windows.iter().position(|w| w.id == id)?;
        let rect = self.clip(self.windows[index].rect);
        self.damage.add(rect);
        self.windows.get_mut(index)
    }

    /// Mark a window rect dirty after a surface update.
    pub fn damage_window(&mut self, id: u32) {
        if let Some(window) = self.windows.iter().find(|w| w.id == id) {
            let rect = self.clip(window.rect);
            self.damage.add(rect);
        }
    }

    /// Compose visible windows into `out` and return the damage of the frame.
    pub fn compose(&mut self, out: &mut [Color]) -> DamageList {
        let needed = (self.width as usize).saturating_mul(self.height as usize);
        if out.len() < needed {
            return DamageList::default();
        }
        out[..needed].fill(0);

        for window in &self.windows {
            if !window.visible {
                continue;
            }
            let Some(visible) = window
                .rect
                .intersect(Rect::new(0, 0, self.width, self.height))
            else {
                continue;
            };
            let src_x = (visible.x - window.rect.x) as u32;
            let src_y = (visible.y - window.rect.y) as u32;
            for row in 0..visible.h {
                let dst_y = visible.y as u32 + row;
                let src_row = src_y + row;
                for col in 0..visible.w {
                    let dst_x = visible.x as u32 + col;
                    let src_col = src_x + col;
                    if let Some(color) = window.surface.pixel(src_col, src_row) {
                        let index = (dst_y as usize) * (self.width as usize) + (dst_x as usize);
                        if let Some(slot) = out.get_mut(index) {
                            *slot = color;
                        }
                    }
                }
            }
            self.damage.add(visible);
        }

        self.damage.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rect::Rect;

    #[test]
    fn surface_pixels() {
        let mut s = Surface::new(4, 2);
        assert!(s.put_pixel(1, 1, 0xff00_00ff));
        assert_eq!(s.pixel(1, 1), Some(0xff00_00ff));
        assert!(!s.put_pixel(4, 0, 0));
        assert_eq!(s.pixel(4, 0), None);
    }

    #[test]
    fn compose_window() {
        let mut c = Compositor::new(8, 8);
        let mut w = Window::new(1, Rect::new(2, 2, 3, 3));
        w.surface.fill(0x00ff_0000);
        c.add_window(w);
        let mut out = vec![0u32; 64];
        let damage = c.compose(&mut out);
        assert!(!damage.is_empty());
        assert_eq!(out[2 * 8 + 2], 0x00ff_0000);
        assert_eq!(out[0], 0);
    }

    #[test]
    fn visible_rect_is_clipped() {
        let mut c = Compositor::new(4, 4);
        let mut w = Window::new(1, Rect::new(2, 2, 8, 8));
        w.surface.fill(1);
        c.add_window(w);
        let mut out = vec![0u32; 16];
        let damage = c.compose(&mut out);
        assert_eq!(damage.bounding_box(), Some(Rect::new(2, 2, 2, 2)));
    }
}

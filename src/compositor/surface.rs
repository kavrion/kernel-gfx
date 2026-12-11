//! CPU surfaces: packed 32-bit pixels, clipped fills and opaque blits.
//!
//! The compositor never touches a framebuffer directly. It renders into a
//! [`Surface`] owned by the caller (host tests, the kernel, or a future
//! userland compositor) and the backend copies the finished image into the
//! scanout buffer.

use alloc::vec;
use alloc::vec::Vec;

use crate::rect::Rect;

/// 32-bit pixel. The byte order is defined by the backend; the DRM path uses
/// little-endian XRGB8888 words.
pub type Color = u32;

/// An owned, CPU-drawn surface of `width * height` packed pixels.
#[derive(Clone, Debug)]
pub struct Surface {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Surface {
    /// Allocates a black surface. Zero-sized surfaces are valid and allocate
    /// nothing.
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

    /// Number of pixels (`width * height`).
    pub fn len(&self) -> usize {
        self.pixels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    /// Read-only pixel storage in row-major order.
    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    /// Mutable pixel storage in row-major order.
    pub fn pixels_mut(&mut self) -> &mut [Color] {
        &mut self.pixels
    }

    /// The screen-space rectangle covered by this surface.
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    /// Fills every pixel with `color`.
    pub fn fill(&mut self, color: Color) {
        self.pixels.fill(color);
    }

    /// Writes one pixel, returning `false` when `(x, y)` is outside.
    pub fn put_pixel(&mut self, x: u32, y: u32, color: Color) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let index = (y as usize) * (self.width as usize) + (x as usize);
        match self.pixels.get_mut(index) {
            Some(slot) => {
                *slot = color;
                true
            }
            None => false,
        }
    }

    /// Reads one pixel, or `None` when `(x, y)` is outside.
    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y as usize) * (self.width as usize) + (x as usize);
        self.pixels.get(index).copied()
    }

    /// Fills `rect` with `color`, clipping to the surface bounds. Returns
    /// `true` when at least one pixel was written.
    pub fn fill_rect(&mut self, rect: Rect, color: Color) -> bool {
        let Some(visible) = rect.intersect(self.bounds()) else {
            return false;
        };
        let width = self.width as usize;
        let x0 = visible.x as usize;
        let count = visible.w as usize;
        let rows = visible.y as usize..visible.y as usize + visible.h as usize;
        for row in rows {
            let start = row.saturating_mul(width).saturating_add(x0);
            if let Some(line) = self.pixels.get_mut(start..start.saturating_add(count)) {
                line.fill(color);
            }
        }
        true
    }

    /// Copies `src_rect` from `src` with no blending.
    ///
    /// `(dst_x, dst_y)` is the destination of the source surface origin, so a
    /// source pixel `(x, y)` lands at `(dst_x + x, dst_y + y)`. Both the source
    /// rectangle and the destination are clipped. The method returns `false`
    /// when nothing overlaps.
    pub fn blit(&mut self, src: &Surface, src_rect: Rect, dst_x: i32, dst_y: i32) -> bool {
        let Some(src_visible) = src_rect.intersect(src.bounds()) else {
            return false;
        };
        let mapped = Rect::new(
            dst_x.saturating_add(src_visible.x),
            dst_y.saturating_add(src_visible.y),
            src_visible.w,
            src_visible.h,
        );
        let Some(dst_visible) = mapped.intersect(self.bounds()) else {
            return false;
        };
        let src_x = (src_visible.x + (dst_visible.x - mapped.x)) as usize;
        let src_y = (src_visible.y + (dst_visible.y - mapped.y)) as usize;
        let dst_x = dst_visible.x as usize;
        let dst_y = dst_visible.y as usize;
        let width = dst_visible.w as usize;
        let src_stride = src.width as usize;
        let dst_stride = self.width as usize;
        if width == 0 || dst_visible.h == 0 {
            return false;
        }
        for row in 0..dst_visible.h as usize {
            let src_start = (src_y + row)
                .saturating_mul(src_stride)
                .saturating_add(src_x);
            let dst_start = (dst_y + row)
                .saturating_mul(dst_stride)
                .saturating_add(dst_x);
            let Some(source) = src.pixels.get(src_start..src_start.saturating_add(width)) else {
                return false;
            };
            let Some(target) = self
                .pixels
                .get_mut(dst_start..dst_start.saturating_add(width))
            else {
                return false;
            };
            target.copy_from_slice(source);
        }
        true
    }

    /// Resizes the surface, preserving the overlapping top-left region.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == self.width && height == self.height {
            return;
        }
        let mut resized = Surface::new(width, height);
        let copy_width = self.width.min(width) as usize;
        let copy_height = self.height.min(height) as usize;
        if copy_width > 0 {
            let src_stride = self.width as usize;
            let dst_stride = width as usize;
            for row in 0..copy_height {
                let src = row.saturating_mul(src_stride);
                let dst = row.saturating_mul(dst_stride);
                let Some(source) = self.pixels.get(src..src.saturating_add(copy_width)) else {
                    break;
                };
                let Some(target) = resized.pixels.get_mut(dst..dst.saturating_add(copy_width))
                else {
                    break;
                };
                target.copy_from_slice(source);
            }
        }
        *self = resized;
    }

    /// Copies this surface into a row-major destination with an explicit
    /// stride in pixels (the DRM dumb-buffer pitch is stride in bytes).
    ///
    /// Returns `false` when the stride is narrower than the surface or the
    /// destination is too short. Nothing is written in that case.
    pub fn copy_to_stride(&self, dst: &mut [Color], stride: usize) -> bool {
        if self.width == 0 || self.height == 0 {
            return true;
        }
        let width = self.width as usize;
        let height = self.height as usize;
        let Some(needed) = height
            .checked_sub(1)
            .and_then(|rows| rows.checked_mul(stride))
            .and_then(|last| last.checked_add(width))
        else {
            return false;
        };
        if stride < width || dst.len() < needed {
            return false;
        }
        for (row, source) in self.pixels.chunks_exact(width).enumerate() {
            let start = row.saturating_mul(stride);
            let Some(target) = dst.get_mut(start..start.saturating_add(width)) else {
                return false;
            };
            target.copy_from_slice(source);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_and_clip_rect() {
        let mut surface = Surface::new(6, 4);
        assert!(surface.fill_rect(Rect::new(-2, -1, 4, 3), 7));
        assert_eq!(surface.pixel(0, 0), Some(7));
        assert_eq!(surface.pixel(1, 1), Some(7));
        assert_eq!(surface.pixel(2, 1), Some(0));
        assert!(!surface.fill_rect(Rect::new(20, 20, 4, 4), 9));
    }

    #[test]
    fn blit_is_opaque_and_clipped() {
        let mut src = Surface::new(3, 2);
        src.fill(5);
        let mut dst = Surface::new(4, 4);
        assert!(dst.blit(&src, Rect::new(0, 0, 3, 2), 2, 1));
        assert_eq!(dst.pixel(2, 1), Some(5));
        assert_eq!(dst.pixel(4, 1), None);
        assert_eq!(dst.pixel(2, 0), Some(0));
        assert!(!dst.blit(&src, Rect::new(9, 9, 1, 1), 0, 0));
    }

    #[test]
    fn resize_preserves_overlap() {
        let mut surface = Surface::new(2, 2);
        surface.put_pixel(0, 0, 1);
        surface.put_pixel(1, 1, 2);
        surface.resize(3, 1);
        assert_eq!(surface.width(), 3);
        assert_eq!(surface.height(), 1);
        assert_eq!(surface.pixel(0, 0), Some(1));
        assert_eq!(surface.pixel(1, 0), Some(0));
    }

    #[test]
    fn copy_to_stride_checks_capacity() {
        let mut surface = Surface::new(2, 2);
        surface.fill(3);
        let mut dst = [0u32; 8];
        assert!(surface.copy_to_stride(&mut dst, 4));
        assert_eq!(dst[0], 3);
        assert_eq!(dst[1], 3);
        assert_eq!(dst[2], 0);
        assert_eq!(dst[5], 3);
        assert!(!surface.copy_to_stride(&mut dst, 1));
        let mut short = [0u32; 3];
        assert!(!surface.copy_to_stride(&mut short, 2));
    }
}

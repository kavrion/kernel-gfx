//! Safe glyph blitting over a caller-owned GOP framebuffer.
//!
//! [`FbSurface`] requires a 32-bit RGB/BGR framebuffer (`bpp = 4`), honours
//! `stride` for every access and never performs an unsafe cast: pixels are
//! written as little-endian words into the caller's `&mut [u8]`.
//!
//! Scrolling copies only the visible width of each scanline with
//! [`slice::copy_within`], so the stride padding and every byte outside the
//! scrolled band stay untouched.

use crate::font::{self, GLYPH_HEIGHT, GLYPH_WIDTH, Glyph};
use crate::framebuffer::{Framebuffer, GfxError, PixelFormat};
use crate::text::ConsoleSurface;

/// Height in pixels of the cursor underline.
pub const CURSOR_HEIGHT: u32 = 2;

/// A cell-oriented surface view over a [`Framebuffer`] and its backing buffer.
pub struct FbSurface<'a> {
    framebuffer: &'a Framebuffer,
    buffer: &'a mut [u8],
    columns: u32,
    rows: u32,
}

impl<'a> FbSurface<'a> {
    /// Validates geometry and format and creates a surface view.
    ///
    /// Only `bpp = 4` with [`PixelFormat::Rgb`] or [`PixelFormat::Bgr`] is
    /// supported; other formats are rejected with
    /// [`GfxError::UnsupportedFormat`]. An invalid descriptor returns
    /// [`GfxError::OutOfBounds`] and a short buffer returns
    /// [`GfxError::BufferTooSmall`].
    pub fn new(framebuffer: &'a Framebuffer, buffer: &'a mut [u8]) -> Result<Self, GfxError> {
        if framebuffer.bpp != 4
            || !matches!(framebuffer.format, PixelFormat::Rgb | PixelFormat::Bgr)
        {
            return Err(GfxError::UnsupportedFormat);
        }
        if !framebuffer.is_valid() {
            return Err(GfxError::OutOfBounds);
        }
        if buffer.len() < framebuffer.size {
            return Err(GfxError::BufferTooSmall);
        }
        Ok(Self {
            framebuffer,
            buffer,
            columns: framebuffer.width / GLYPH_WIDTH,
            rows: framebuffer.height / GLYPH_HEIGHT,
        })
    }

    /// The underlying framebuffer descriptor.
    pub const fn framebuffer(&self) -> &Framebuffer {
        self.framebuffer
    }

    /// Number of complete text columns that fit on the surface.
    pub const fn columns(&self) -> u32 {
        self.columns
    }

    /// Number of complete text rows that fit on the surface.
    pub const fn rows(&self) -> u32 {
        self.rows
    }

    /// Reads one packed pixel word, honouring the stride.
    pub fn pixel(&self, x: u32, y: u32) -> Option<u32> {
        let offset = self.framebuffer.pixel_offset(x, y)?;
        let end = offset.checked_add(4)?;
        let bytes = self.buffer.get(offset..end)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    }

    /// Writes one packed pixel word, honouring the stride.
    pub fn put_pixel(&mut self, x: u32, y: u32, color: u32) -> Result<(), GfxError> {
        let offset = self
            .framebuffer
            .pixel_offset(x, y)
            .ok_or(GfxError::OutOfBounds)?;
        let end = offset.checked_add(4).ok_or(GfxError::OutOfBounds)?;
        let pixel = self
            .buffer
            .get_mut(offset..end)
            .ok_or(GfxError::OutOfBounds)?;
        pixel.copy_from_slice(&color.to_le_bytes());
        Ok(())
    }

    /// Fills a clipped rectangle with a packed pixel word.
    ///
    /// Rectangles partially or fully outside the framebuffer are clipped; only
    /// the visible width of each scanline is written, so stride padding is
    /// preserved.
    pub fn fill_rect(
        &mut self,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        color: u32,
    ) -> Result<(), GfxError> {
        let x0 = u64::from(x).min(u64::from(self.framebuffer.width)) as u32;
        let x1 = (u64::from(x) + u64::from(width)).min(u64::from(self.framebuffer.width)) as u32;
        let y0 = u64::from(y).min(u64::from(self.framebuffer.height)) as u32;
        let y1 = (u64::from(y) + u64::from(height)).min(u64::from(self.framebuffer.height)) as u32;
        if x0 >= x1 || y0 >= y1 {
            return Ok(());
        }
        let count = (x1 - x0) as usize;
        let row_bytes = count.checked_mul(4).ok_or(GfxError::OutOfBounds)?;
        let pixel = color.to_le_bytes();
        for row in y0..y1 {
            let offset = self
                .framebuffer
                .pixel_offset(x0, row)
                .ok_or(GfxError::OutOfBounds)?;
            let end = offset.checked_add(row_bytes).ok_or(GfxError::OutOfBounds)?;
            let line = self
                .buffer
                .get_mut(offset..end)
                .ok_or(GfxError::OutOfBounds)?;
            for word in line.as_chunks_mut::<4>().0 {
                *word = pixel;
            }
        }
        Ok(())
    }

    /// Draws one 8x16 glyph at a pixel coordinate, clipping at the edges.
    ///
    /// `foreground` and `background` are packed pixel words (see
    /// [`PixelFormat::pack_rgb`]). Every scanline write uses the framebuffer
    /// stride, never `width * 4`.
    pub fn draw_glyph(
        &mut self,
        x: u32,
        y: u32,
        glyph: &Glyph,
        foreground: u32,
        background: u32,
    ) -> Result<(), GfxError> {
        let x1 =
            (u64::from(x) + u64::from(GLYPH_WIDTH)).min(u64::from(self.framebuffer.width)) as u32;
        let y1 =
            (u64::from(y) + u64::from(GLYPH_HEIGHT)).min(u64::from(self.framebuffer.height)) as u32;
        if x >= x1 || y >= y1 {
            return Ok(());
        }
        let count = (x1 - x) as usize;
        let foreground = foreground.to_le_bytes();
        let background = background.to_le_bytes();
        let mut line = [0u8; (GLYPH_WIDTH as usize) * 4];
        for pixel_y in y..y1 {
            let bits = glyph[(pixel_y - y) as usize];
            for pixel_x in 0..count {
                let word = if bits & (0x80u8 >> pixel_x) != 0 {
                    &foreground
                } else {
                    &background
                };
                let start = pixel_x * 4;
                line[start..start + 4].copy_from_slice(word);
            }
            let offset = self
                .framebuffer
                .pixel_offset(x, pixel_y)
                .ok_or(GfxError::OutOfBounds)?;
            let end = offset.checked_add(count * 4).ok_or(GfxError::OutOfBounds)?;
            let target = self
                .buffer
                .get_mut(offset..end)
                .ok_or(GfxError::OutOfBounds)?;
            target.copy_from_slice(&line[..count * 4]);
        }
        Ok(())
    }

    /// Erases one cell to the background word.
    pub fn erase_cell(&mut self, column: u32, row: u32, background: u32) -> Result<(), GfxError> {
        let (x, y) = self.cell_origin(column, row)?;
        self.fill_rect(x, y, GLYPH_WIDTH, GLYPH_HEIGHT, background)
    }

    /// Draws a two-pixel cursor underline under one cell.
    pub fn draw_cursor(&mut self, column: u32, row: u32, foreground: u32) -> Result<(), GfxError> {
        let (x, y) = self.cell_origin(column, row)?;
        self.fill_rect(
            x,
            y + GLYPH_HEIGHT - CURSOR_HEIGHT,
            GLYPH_WIDTH,
            CURSOR_HEIGHT,
            foreground,
        )
    }

    /// Clears the whole surface to the background word.
    pub fn clear(&mut self, background: u32) -> Result<(), GfxError> {
        self.fill_rect(
            0,
            0,
            self.framebuffer.width,
            self.framebuffer.height,
            background,
        )
    }

    /// Scrolls rows `top..bottom` up by `lines` cell rows.
    ///
    /// Only the visible width of the band is copied; bytes outside the band
    /// (rows above `top`, rows below `bottom`, and stride padding) are left
    /// untouched. The exposed bottom rows are cleared to `background`.
    pub fn scroll_up(
        &mut self,
        top: u32,
        bottom: u32,
        lines: u32,
        background: u32,
    ) -> Result<(), GfxError> {
        if top >= bottom || bottom > self.rows || self.rows == 0 {
            return Err(GfxError::OutOfBounds);
        }
        let lines = lines.min(bottom - top);
        if lines == 0 {
            return Ok(());
        }
        let row_bytes = (self.framebuffer.width as usize)
            .checked_mul(4)
            .ok_or(GfxError::OutOfBounds)?;
        let shift = lines * GLYPH_HEIGHT;
        let first_y = top * GLYPH_HEIGHT;
        let last_y = (bottom - lines) * GLYPH_HEIGHT;
        for pixel_y in first_y..last_y {
            let source = self
                .framebuffer
                .pixel_offset(0, pixel_y + shift)
                .ok_or(GfxError::OutOfBounds)?;
            let destination = self
                .framebuffer
                .pixel_offset(0, pixel_y)
                .ok_or(GfxError::OutOfBounds)?;
            let source_end = source.checked_add(row_bytes).ok_or(GfxError::OutOfBounds)?;
            let destination_end = destination
                .checked_add(row_bytes)
                .ok_or(GfxError::OutOfBounds)?;
            if destination_end > self.buffer.len() || source_end > self.buffer.len() {
                return Err(GfxError::BufferTooSmall);
            }
            self.buffer.copy_within(source..source_end, destination);
        }
        self.fill_rect(
            0,
            (bottom - lines) * GLYPH_HEIGHT,
            self.framebuffer.width,
            lines * GLYPH_HEIGHT,
            background,
        )
    }

    fn cell_origin(&self, column: u32, row: u32) -> Result<(u32, u32), GfxError> {
        if column >= self.columns || row >= self.rows {
            return Err(GfxError::OutOfBounds);
        }
        Ok((column * GLYPH_WIDTH, row * GLYPH_HEIGHT))
    }
}

impl ConsoleSurface for FbSurface<'_> {
    fn cell_width(&self) -> u32 {
        GLYPH_WIDTH
    }

    fn cell_height(&self) -> u32 {
        GLYPH_HEIGHT
    }

    fn columns(&self) -> u32 {
        self.columns
    }

    fn rows(&self) -> u32 {
        self.rows
    }

    fn draw_cell(
        &mut self,
        column: u32,
        row: u32,
        glyph: u8,
        foreground: u32,
        background: u32,
    ) -> Result<(), GfxError> {
        let (x, y) = self.cell_origin(column, row)?;
        self.draw_glyph(x, y, font::glyph(glyph), foreground, background)
    }

    fn erase_cell(&mut self, column: u32, row: u32, background: u32) -> Result<(), GfxError> {
        FbSurface::erase_cell(self, column, row, background)
    }

    fn draw_cursor(&mut self, column: u32, row: u32, foreground: u32) -> Result<(), GfxError> {
        FbSurface::draw_cursor(self, column, row, foreground)
    }

    fn clear_all(&mut self, background: u32) -> Result<(), GfxError> {
        self.clear(background)
    }

    fn scroll_up(
        &mut self,
        top: u32,
        bottom: u32,
        lines: u32,
        background: u32,
    ) -> Result<(), GfxError> {
        FbSurface::scroll_up(self, top, bottom, lines, background)
    }
}

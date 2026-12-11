//! Framebuffer descriptor and safe pixel access for caller-owned buffers.

/// Pixel format reported by GOP/DRM.
///
/// `Rgb` and `Bgr` name the byte order in memory for 4-byte pixels. The
/// reserved fourth byte is zero.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PixelFormat {
    #[default]
    Rgb = 0,
    Bgr = 1,
    BitMask = 2,
    Unknown = 3,
}

impl PixelFormat {
    /// Packs 8-bit channels into a little-endian 32-bit pixel word.
    ///
    /// `Rgb` produces the byte sequence `R, G, B, 0`; `Bgr` produces
    /// `B, G, R, 0`. Mask and unknown formats return `None`.
    pub const fn pack_rgb(self, red: u8, green: u8, blue: u8) -> Option<u32> {
        let red = red as u32;
        let green = green as u32;
        let blue = blue as u32;
        match self {
            Self::Rgb => Some(red | (green << 8) | (blue << 16)),
            Self::Bgr => Some(blue | (green << 8) | (red << 16)),
            Self::BitMask | Self::Unknown => None,
        }
    }
}

/// Graphics errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GfxError {
    OutOfBounds,
    BufferTooSmall,
    UnsupportedFormat,
}

/// Geometry of a linear framebuffer.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    /// Bytes per scanline.
    pub stride: u32,
    /// Bytes per pixel (3 or 4 supported by `put_pixel`).
    pub bpp: u32,
    pub format: PixelFormat,
    pub size: usize,
}

impl Framebuffer {
    pub const fn new(
        width: u32,
        height: u32,
        stride: u32,
        bpp: u32,
        format: PixelFormat,
        size: usize,
    ) -> Self {
        Self {
            width,
            height,
            stride,
            bpp,
            format,
            size,
        }
    }

    pub const fn required_size(&self) -> u64 {
        if self.stride == 0 || self.bpp == 0 {
            return 0;
        }
        self.stride as u64 * self.height as u64
    }

    pub fn is_valid(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.stride >= self.width.saturating_mul(self.bpp)
            && self.required_size() <= self.size as u64
    }

    /// Byte offset of a pixel inside the framebuffer, if in bounds.
    pub fn pixel_offset(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height || self.bpp == 0 {
            return None;
        }
        let offset = (y as u64)
            .checked_mul(self.stride as u64)?
            .checked_add((x as u64).checked_mul(self.bpp as u64)?)?;
        let end = offset.checked_add(self.bpp as u64)?;
        if end > self.size as u64 {
            return None;
        }
        Some(offset as usize)
    }

    /// Write a 32-bit pixel into a caller-owned buffer.
    pub fn put_pixel(&self, buf: &mut [u8], x: u32, y: u32, color: u32) -> Result<(), GfxError> {
        if buf.len() < self.size {
            return Err(GfxError::BufferTooSmall);
        }
        let offset = self.pixel_offset(x, y).ok_or(GfxError::OutOfBounds)?;
        let bytes = color.to_le_bytes();
        match self.bpp {
            4 => {
                buf[offset..offset + 4].copy_from_slice(&bytes);
                Ok(())
            }
            3 => {
                buf[offset..offset + 3].copy_from_slice(&bytes[..3]);
                Ok(())
            }
            _ => Err(GfxError::UnsupportedFormat),
        }
    }

    /// Fill the whole framebuffer with a color.
    pub fn clear(&self, buf: &mut [u8], color: u32) -> Result<(), GfxError> {
        if buf.len() < self.size {
            return Err(GfxError::BufferTooSmall);
        }
        for y in 0..self.height {
            for x in 0..self.width {
                self.put_pixel(buf, x, y, color)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fb() -> Framebuffer {
        Framebuffer::new(4, 3, 16, 4, PixelFormat::Bgr, 48)
    }

    #[test]
    fn validates_geometry() {
        let f = fb();
        assert!(f.is_valid());
        assert_eq!(f.required_size(), 48);
        assert_eq!(f.pixel_offset(0, 0), Some(0));
        assert_eq!(f.pixel_offset(3, 2), Some(44));
        assert_eq!(f.pixel_offset(4, 0), None);
        assert_eq!(f.pixel_offset(0, 3), None);
    }

    #[test]
    fn writes_pixels() {
        let f = fb();
        let mut buf = [0u8; 48];
        f.put_pixel(&mut buf, 1, 1, 0x00ff_00ff).unwrap();
        assert_eq!(f.pixel_offset(1, 1), Some(20));
        assert_eq!(&buf[20..24], &0x00ff_00ffu32.to_le_bytes());
    }

    #[test]
    fn rejects_small_buffers() {
        let f = fb();
        let mut buf = [0u8; 4];
        assert_eq!(
            f.put_pixel(&mut buf, 0, 0, 0),
            Err(GfxError::BufferTooSmall)
        );
    }

    #[test]
    fn rejects_unsupported_bpp() {
        let f = Framebuffer::new(1, 1, 8, 8, PixelFormat::Unknown, 8);
        let mut buf = [0u8; 8];
        assert_eq!(
            f.put_pixel(&mut buf, 0, 0, 0),
            Err(GfxError::UnsupportedFormat)
        );
    }

    #[test]
    fn packs_rgb_and_bgr_words() {
        assert_eq!(
            PixelFormat::Rgb.pack_rgb(0x12, 0x34, 0x56),
            Some(0x0056_3412)
        );
        assert_eq!(
            PixelFormat::Bgr.pack_rgb(0x12, 0x34, 0x56),
            Some(0x0012_3456)
        );
        assert_eq!(PixelFormat::BitMask.pack_rgb(1, 2, 3), None);
        assert_eq!(PixelFormat::Unknown.pack_rgb(1, 2, 3), None);
    }
}

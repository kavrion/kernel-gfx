//! Host tests for safe glyph blitting, cursor erase and band scrolling.

use kernel_gfx::font;
use kernel_gfx::{ConsoleSurface, FbSurface, Framebuffer, GfxError, PixelFormat, TextGrid};

fn pixel(fb: &Framebuffer, buf: &[u8], x: u32, y: u32) -> u32 {
    let offset = fb.pixel_offset(x, y).expect("pixel in bounds");
    u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap())
}

fn assert_glyph_at(
    fb: &Framebuffer,
    buf: &[u8],
    x: u32,
    y: u32,
    glyph: &font::Glyph,
    foreground: u32,
    background: u32,
) {
    for (row, &bits) in glyph.iter().enumerate() {
        for column in 0..8u32 {
            let expected = if bits & (0x80u8 >> column) != 0 {
                foreground
            } else {
                background
            };
            assert_eq!(
                pixel(fb, buf, x + column, y + row as u32),
                expected,
                "glyph mismatch at ({}, {})",
                x + column,
                y + row as u32
            );
        }
    }
}

fn assert_padding(fb: &Framebuffer, buf: &[u8], sentinel: u8) {
    let used = (fb.width * 4) as usize;
    let stride = fb.stride as usize;
    for row in 0..fb.height as usize {
        let start = row * stride + used;
        let end = (row + 1) * stride;
        assert!(
            buf[start..end].iter().all(|&byte| byte == sentinel),
            "stride padding of row {row} changed"
        );
    }
}

#[test]
fn glyph_layout_with_padded_stride_and_both_formats() {
    for format in [PixelFormat::Rgb, PixelFormat::Bgr] {
        let width = 20;
        let height = 20;
        let stride = 96;
        let fb = Framebuffer::new(width, height, stride, 4, format, (stride * height) as usize);
        let mut buf = vec![0xA5u8; fb.size];
        let foreground = format.pack_rgb(0xF0, 0x20, 0x10).unwrap();
        let background = format.pack_rgb(0x00, 0x08, 0x10).unwrap();

        {
            let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
            assert_eq!(surface.columns(), 2);
            assert_eq!(surface.rows(), 1);
            surface
                .draw_glyph(0, 0, font::glyph(b'A'), foreground, background)
                .unwrap();
        }

        assert_glyph_at(&fb, &buf, 0, 0, font::glyph(b'A'), foreground, background);
        assert_eq!(pixel(&fb, &buf, 8, 0), u32::from_le_bytes([0xA5; 4]));
        let offset = fb.pixel_offset(2, 2).unwrap();
        assert_eq!(&buf[offset..offset + 4], &foreground.to_le_bytes());
        assert_padding(&fb, &buf, 0xA5);
    }
}

#[test]
fn cursor_underline_can_be_erased() {
    let fb = Framebuffer::new(8, 16, 32, 4, PixelFormat::Rgb, 512);
    let mut buf = vec![0u8; fb.size];
    let foreground = PixelFormat::Rgb.pack_rgb(0xE0, 0xE0, 0xE0).unwrap();
    let background = PixelFormat::Rgb.pack_rgb(0x10, 0x20, 0x30).unwrap();
    let cursor = PixelFormat::Rgb.pack_rgb(0xFF, 0x40, 0x00).unwrap();
    let erased = PixelFormat::Rgb.pack_rgb(0x01, 0x02, 0x03).unwrap();

    {
        let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
        surface
            .draw_glyph(0, 0, font::glyph(b'A'), foreground, background)
            .unwrap();
        surface.draw_cursor(0, 0, cursor).unwrap();
    }
    for x in 0..8 {
        for y in 14..16 {
            assert_eq!(pixel(&fb, &buf, x, y), cursor);
        }
    }

    {
        let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
        surface.erase_cell(0, 0, erased).unwrap();
        assert_eq!(surface.erase_cell(1, 0, erased), Err(GfxError::OutOfBounds));
        assert_eq!(
            surface.draw_cursor(1, 0, cursor),
            Err(GfxError::OutOfBounds)
        );
    }
    for x in 0..8 {
        for y in 0..16 {
            assert_eq!(pixel(&fb, &buf, x, y), erased);
        }
    }
}

#[test]
fn band_scroll_preserves_bytes_outside_the_band() {
    let width = 16;
    let height = 48;
    let stride = 72;
    let fb = Framebuffer::new(
        width,
        height,
        stride,
        4,
        PixelFormat::Bgr,
        (stride * height) as usize,
    );
    let mut buf = vec![0xCCu8; fb.size];
    let first = PixelFormat::Bgr.pack_rgb(0x0A, 0x0A, 0x0A).unwrap();
    let second = PixelFormat::Bgr.pack_rgb(0x0B, 0x0B, 0x0B).unwrap();
    let third = PixelFormat::Bgr.pack_rgb(0x0C, 0x0C, 0x0C).unwrap();
    let erased = PixelFormat::Bgr.pack_rgb(0x0D, 0x0D, 0x0D).unwrap();

    {
        let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
        assert_eq!(surface.columns(), 2);
        assert_eq!(surface.rows(), 3);
        surface.fill_rect(0, 0, width, 16, first).unwrap();
        surface.fill_rect(0, 16, width, 16, second).unwrap();
        surface.fill_rect(0, 32, width, 16, third).unwrap();
        surface.scroll_up(1, 3, 1, erased).unwrap();
        assert_eq!(
            surface.scroll_up(2, 1, 1, erased),
            Err(GfxError::OutOfBounds)
        );
        assert_eq!(
            surface.scroll_up(0, 4, 1, erased),
            Err(GfxError::OutOfBounds)
        );
        assert_eq!(surface.scroll_up(0, 1, 0, erased), Ok(()));
    }

    for x in 0..width {
        assert_eq!(pixel(&fb, &buf, x, 0), first);
        assert_eq!(pixel(&fb, &buf, x, 20), third);
        assert_eq!(pixel(&fb, &buf, x, 40), erased);
    }
    assert_padding(&fb, &buf, 0xCC);
}

#[test]
fn rejects_unsupported_formats_and_buffers() {
    let mut buf = [0u8; 64];
    let three_bytes = Framebuffer::new(4, 4, 16, 3, PixelFormat::Rgb, 64);
    assert_eq!(
        FbSurface::new(&three_bytes, &mut buf).err(),
        Some(GfxError::UnsupportedFormat)
    );

    let mask = Framebuffer::new(4, 4, 16, 4, PixelFormat::BitMask, 64);
    assert_eq!(
        FbSurface::new(&mask, &mut buf).err(),
        Some(GfxError::UnsupportedFormat)
    );

    let unknown = Framebuffer::new(4, 4, 16, 4, PixelFormat::Unknown, 64);
    assert_eq!(
        FbSurface::new(&unknown, &mut buf).err(),
        Some(GfxError::UnsupportedFormat)
    );

    let valid = Framebuffer::new(4, 4, 16, 4, PixelFormat::Rgb, 64);
    let mut short = [0u8; 32];
    assert_eq!(
        FbSurface::new(&valid, &mut short).err(),
        Some(GfxError::BufferTooSmall)
    );

    let invalid = Framebuffer::new(0, 4, 16, 4, PixelFormat::Rgb, 64);
    assert_eq!(
        FbSurface::new(&invalid, &mut buf).err(),
        Some(GfxError::OutOfBounds)
    );
}

#[test]
fn grid_renders_through_console_surface() {
    let width = 80;
    let height = 32;
    let stride = 336;
    let fb = Framebuffer::new(
        width,
        height,
        stride,
        4,
        PixelFormat::Rgb,
        (stride * height) as usize,
    );
    let mut buf = vec![0x5Au8; fb.size];
    let foreground = PixelFormat::Rgb.pack_rgb(0xE8, 0xE8, 0xE8).unwrap();
    let background = PixelFormat::Rgb.pack_rgb(0x08, 0x10, 0x18).unwrap();
    let cursor = PixelFormat::Rgb.pack_rgb(0xFF, 0x00, 0x00).unwrap();
    let grid = {
        let mut grid = TextGrid::new(10, 2).unwrap();
        grid.print("Hi\nok");
        assert_eq!(grid.cursor(), (2, 1));
        grid
    };

    {
        let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
        assert_eq!(surface.cell_width(), 8);
        assert_eq!(surface.cell_height(), 16);
        assert_eq!(surface.columns(), 10);
        assert_eq!(surface.rows(), 2);
        grid.render(&mut surface, foreground, background, cursor)
            .unwrap();
        let mut too_wide = TextGrid::new(11, 2).unwrap();
        too_wide.print("x");
        assert_eq!(
            too_wide.render(&mut surface, foreground, background, cursor),
            Err(GfxError::OutOfBounds)
        );
    }

    for (column, byte) in (*b"Hi").into_iter().enumerate() {
        assert_glyph_at(
            &fb,
            &buf,
            column as u32 * 8,
            0,
            font::glyph(byte),
            foreground,
            background,
        );
    }
    for (column, byte) in (*b"ok").into_iter().enumerate() {
        assert_glyph_at(
            &fb,
            &buf,
            column as u32 * 8,
            16,
            font::glyph(byte),
            foreground,
            background,
        );
    }
    for x in 0..8 {
        assert_eq!(pixel(&fb, &buf, 16 + x, 30), cursor);
    }

    {
        let mut surface = FbSurface::new(&fb, &mut buf).unwrap();
        surface.clear_all(background).unwrap();
    }
    for x in 0..width {
        for y in 0..height {
            assert_eq!(pixel(&fb, &buf, x, y), background);
        }
    }
    assert_padding(&fb, &buf, 0x5A);
}

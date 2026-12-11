//! Bitmap text over a [`Surface`], with foreground/background colours,
//! wrapping and a rectangular clip.

use crate::font::{self, GLYPH_HEIGHT, GLYPH_WIDTH, Glyph};
use crate::rect::Rect;

use super::surface::{Color, Surface};

/// Height of one text row in pixels.
pub const TEXT_LINE_HEIGHT: i32 = GLYPH_HEIGHT as i32;
/// Width of one text cell in pixels.
pub const TEXT_CELL_WIDTH: i32 = GLYPH_WIDTH as i32;

/// Draws `text` at `(x, y)` wrapping at the clip width.
///
/// Every glyph cell paints both foreground and background pixels (opaque
/// text), so the caller does not need to clear the row first. `\n` and `\r`
/// start a new line, `\t` advances to the next four-cell tab stop, and bytes
/// outside printable ASCII use the embedded `?` fallback glyph. Drawing stops
/// when the clip is exhausted. Returns the number of glyph cells that
/// intersected the clip.
pub fn draw_text(
    target: &mut Surface,
    x: i32,
    y: i32,
    clip: Rect,
    text: &str,
    foreground: Color,
    background: Color,
) -> u32 {
    draw_text_impl(target, x, y, clip, text, foreground, background, true)
}

/// Like [`draw_text`] but never wraps: text past the clip's right edge is
/// dropped and only explicit newlines move to the next row.
pub fn draw_text_unwrapped(
    target: &mut Surface,
    x: i32,
    y: i32,
    clip: Rect,
    text: &str,
    foreground: Color,
    background: Color,
) -> u32 {
    draw_text_impl(target, x, y, clip, text, foreground, background, false)
}

#[allow(clippy::too_many_arguments)]
fn draw_text_impl(
    target: &mut Surface,
    x: i32,
    y: i32,
    clip: Rect,
    text: &str,
    foreground: Color,
    background: Color,
    wrap: bool,
) -> u32 {
    let Some(clip) = clip.intersect(target.bounds()) else {
        return 0;
    };
    if clip.is_empty() {
        return 0;
    }
    let right = clip.right();
    let bottom = clip.bottom();
    let mut pen_x = x;
    let mut pen_y = y;
    let mut drawn = 0;

    for character in text.chars() {
        if i64::from(pen_y) >= bottom {
            break;
        }
        match character {
            '\n' => {
                pen_x = x;
                pen_y = pen_y.saturating_add(TEXT_LINE_HEIGHT);
            }
            '\r' => pen_x = x,
            '\t' => {
                let cells = (pen_x.saturating_sub(x) / TEXT_CELL_WIDTH).max(0) as u32;
                let stop = (cells / 4 + 1) * 4;
                pen_x = x.saturating_add((stop * GLYPH_WIDTH) as i32);
                if i64::from(pen_x) >= right {
                    if wrap {
                        pen_x = x;
                        pen_y = pen_y.saturating_add(TEXT_LINE_HEIGHT);
                    } else {
                        break;
                    }
                }
            }
            _ => {
                if i64::from(pen_x) >= right {
                    if wrap {
                        pen_x = x;
                        pen_y = pen_y.saturating_add(TEXT_LINE_HEIGHT);
                        if i64::from(pen_y) >= bottom {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                let byte = if character.is_ascii() && (b' '..=b'~').contains(&(character as u8)) {
                    character as u8
                } else {
                    b'?'
                };
                if draw_glyph(
                    target,
                    pen_x,
                    pen_y,
                    font::glyph(byte),
                    foreground,
                    background,
                    clip,
                ) {
                    drawn += 1;
                }
                pen_x = pen_x.saturating_add(TEXT_CELL_WIDTH);
            }
        }
    }
    drawn
}

fn draw_glyph(
    target: &mut Surface,
    x: i32,
    y: i32,
    glyph: &Glyph,
    foreground: Color,
    background: Color,
    clip: Rect,
) -> bool {
    let cell = Rect::new(x, y, GLYPH_WIDTH, GLYPH_HEIGHT);
    if cell.intersect(clip).is_none() {
        return false;
    }
    for (row, bits) in glyph.iter().enumerate() {
        let pixel_y = y.saturating_add(row as i32);
        if pixel_y < clip.y || i64::from(pixel_y) >= clip.bottom() {
            continue;
        }
        for column in 0..GLYPH_WIDTH {
            let pixel_x = x.saturating_add(column as i32);
            if pixel_x < clip.x || i64::from(pixel_x) >= clip.right() {
                continue;
            }
            let color = if bits & (0x80u8 >> column) != 0 {
                foreground
            } else {
                background
            };
            if pixel_x < 0 || pixel_y < 0 {
                continue;
            }
            target.put_pixel(pixel_x as u32, pixel_y as u32, color);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_spot_checks_known_bits() {
        let mut target = Surface::new(8, 16);
        let clip = target.bounds();
        let drawn = draw_text_unwrapped(&mut target, 0, 0, clip, "!", 0x00ff_ffff, 0x0010_1010);
        assert_eq!(drawn, 1);
        // '!' row 2 is 0x10: only the fourth pixel is foreground.
        assert_eq!(target.pixel(2, 2), Some(0x0010_1010));
        assert_eq!(target.pixel(3, 2), Some(0x00ff_ffff));
        assert_eq!(target.pixel(3, 1), Some(0x0010_1010));
    }

    #[test]
    fn wrapping_uses_clip_width_and_height() {
        let mut target = Surface::new(16, 32);
        let clip = Rect::new(0, 0, 8, 32);
        let drawn = draw_text(&mut target, 0, 0, clip, "AB", 0x00ff_ffff, 0x0000_0000);
        assert_eq!(drawn, 2);
        // 'A' row 2 is 0x3c and 'B' row 2 is 0x7c.
        assert_eq!(target.pixel(2, 2), Some(0x00ff_ffff));
        assert_eq!(target.pixel(2, 18), Some(0x00ff_ffff));
    }

    #[test]
    fn clipping_drops_pixels_and_counts_cells() {
        let mut target = Surface::new(16, 16);
        let drawn = draw_text_unwrapped(&mut target, 4, 0, Rect::new(0, 0, 8, 16), "A", 1, 0);
        assert_eq!(drawn, 1);
        assert_eq!(target.pixel(6, 2), Some(1));
        assert_eq!(target.pixel(7, 2), Some(1));
        assert_eq!(target.pixel(8, 2), Some(0));
        assert_eq!(
            draw_text_unwrapped(&mut target, 0, 0, Rect::new(0, 0, 0, 0), "A", 1, 0),
            0
        );
    }
}

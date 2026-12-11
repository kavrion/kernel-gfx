//! Windows: outer frame, title bar, client surface and theme colours.

use alloc::string::String;

use crate::rect::Rect;

use super::surface::{Color, Surface};

/// Default title-bar height in pixels (one 8x16 text row).
pub const TITLE_BAR_HEIGHT: u32 = 16;
/// Default frame border thickness in pixels.
pub const WINDOW_BORDER: u32 = 1;

/// Colours and geometry of a window frame.
///
/// The compositor draws a solid border around `rect`, a title bar below the
/// top border, and the client [`Surface`] below the title bar. No alpha or
/// compositing effects are applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowStyle {
    /// Border thickness in pixels; `0` disables the border.
    pub border: u32,
    /// Title-bar height in pixels; `0` disables the title bar.
    pub title_height: u32,
    /// Fill used behind client pixels.
    pub background: Color,
    /// Border colour for an unfocused window.
    pub border_color: Color,
    /// Border colour for the focused window.
    pub border_focused: Color,
    /// Title-bar background for an unfocused window.
    pub title_background: Color,
    /// Title-bar background for the focused window.
    pub title_background_focused: Color,
    /// Title text colour for an unfocused window.
    pub title_foreground: Color,
    /// Title text colour for the focused window.
    pub title_foreground_focused: Color,
}

impl WindowStyle {
    /// Decorated default: 1 px border and a 16 px title bar.
    pub const DEFAULT: Self = Self {
        border: WINDOW_BORDER,
        title_height: TITLE_BAR_HEIGHT,
        background: 0x0010_1018,
        border_color: 0x0040_4050,
        border_focused: 0x00e0_8030,
        title_background: 0x0020_2030,
        title_background_focused: 0x0040_6090,
        title_foreground: 0x00c0_c0c8,
        title_foreground_focused: 0x00ff_ffff,
    };

    /// Undecorated window: the client surface covers the whole rectangle.
    pub const BARE: Self = Self {
        border: 0,
        title_height: 0,
        background: 0x0000_0000,
        border_color: 0x0000_0000,
        border_focused: 0x0000_0000,
        title_background: 0x0000_0000,
        title_background_focused: 0x0000_0000,
        title_foreground: 0x0000_0000,
        title_foreground_focused: 0x0000_0000,
    };

    /// Chosen border colour for the focus state.
    pub const fn border_for(&self, focused: bool) -> Color {
        if focused {
            self.border_focused
        } else {
            self.border_color
        }
    }

    /// Chosen title background for the focus state.
    pub const fn title_background_for(&self, focused: bool) -> Color {
        if focused {
            self.title_background_focused
        } else {
            self.title_background
        }
    }

    /// Chosen title foreground for the focus state.
    pub const fn title_foreground_for(&self, focused: bool) -> Color {
        if focused {
            self.title_foreground_focused
        } else {
            self.title_foreground
        }
    }
}

impl Default for WindowStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A z-ordered, decorated window.
///
/// `rect` is the outer frame in screen coordinates. `surface` is the client
/// area with the border and title bar removed; it is reallocated by
/// [`Self::resize`] when the frame changes.
#[derive(Clone, Debug)]
pub struct Window {
    pub id: u32,
    pub rect: Rect,
    pub surface: Surface,
    pub visible: bool,
    pub title: String,
    pub style: WindowStyle,
}

impl Window {
    /// Creates a decorated window with an empty title.
    pub fn new(id: u32, rect: Rect) -> Self {
        Self::with_title(id, rect, "")
    }

    /// Creates a decorated window with a title.
    pub fn with_title(id: u32, rect: Rect, title: impl Into<String>) -> Self {
        let style = WindowStyle::DEFAULT;
        let client = client_rect(rect, style);
        Self {
            id,
            rect,
            surface: Surface::new(client.w, client.h),
            visible: true,
            title: title.into(),
            style,
        }
    }

    /// Creates an undecorated window whose surface matches `rect`.
    pub fn bare(id: u32, rect: Rect) -> Self {
        let style = WindowStyle::BARE;
        Self {
            id,
            rect,
            surface: Surface::new(rect.w, rect.h),
            visible: true,
            title: String::new(),
            style,
        }
    }

    /// Rectangle below the outer border and title bar, in screen space.
    pub fn inner_rect(&self) -> Rect {
        inset(self.rect, self.style.border)
    }

    /// Client rectangle where the surface is copied, in screen space.
    pub fn client_rect(&self) -> Rect {
        client_rect(self.rect, self.style)
    }

    /// Replaces the title text.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Changes the outer size, preserving the overlapping client pixels.
    ///
    /// Returns `false` for a zero width or height. The caller still has to
    /// invalidate the old and new frame in the compositor.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 {
            return false;
        }
        self.rect = Rect::new(self.rect.x, self.rect.y, width, height);
        let client = client_rect(self.rect, self.style);
        self.surface.resize(client.w, client.h);
        true
    }
}

/// Client rectangle for an arbitrary frame and style.
pub fn client_rect(rect: Rect, style: WindowStyle) -> Rect {
    let inner = inset(rect, style.border);
    let title = style.title_height.min(i32::MAX as u32);
    Rect::new(
        inner.x,
        inner.y.saturating_add(title as i32),
        inner.w,
        inner.h.saturating_sub(style.title_height),
    )
}

fn inset(rect: Rect, border: u32) -> Rect {
    let shift = border.min(i32::MAX as u32) as i32;
    Rect::new(
        rect.x.saturating_add(shift),
        rect.y.saturating_add(shift),
        rect.w.saturating_sub(border.saturating_mul(2)),
        rect.h.saturating_sub(border.saturating_mul(2)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decorated_geometry_insets_border_and_title() {
        let window = Window::with_title(1, Rect::new(10, 20, 100, 80), "term");
        assert_eq!(window.inner_rect(), Rect::new(11, 21, 98, 78));
        assert_eq!(window.client_rect(), Rect::new(11, 37, 98, 62));
        assert_eq!(window.surface.width(), 98);
        assert_eq!(window.surface.height(), 62);
    }

    #[test]
    fn bare_window_uses_full_rect() {
        let window = Window::bare(2, Rect::new(3, 4, 30, 20));
        assert_eq!(window.client_rect(), window.rect);
        assert_eq!(window.surface.width(), 30);
        assert_eq!(window.surface.height(), 20);
    }

    #[test]
    fn tiny_frames_clamp_to_empty_client() {
        let window = Window::new(3, Rect::new(0, 0, 2, 10));
        assert_eq!(window.client_rect().w, 0);
        assert!(window.surface.is_empty());
        let window = Window::new(4, Rect::new(0, 0, 10, 17));
        assert_eq!(window.client_rect().h, 0);
    }

    #[test]
    fn resize_preserves_content() {
        let mut window = Window::bare(5, Rect::new(0, 0, 4, 4));
        window.surface.fill(9);
        assert!(window.resize(8, 2));
        assert_eq!(window.surface.width(), 8);
        assert_eq!(window.surface.height(), 2);
        assert_eq!(window.surface.pixel(0, 0), Some(9));
        assert!(!window.resize(0, 2));
    }
}

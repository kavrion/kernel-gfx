//! Software compositor and window-manager primitives.
//!
//! [`Compositor`] owns a screen [`Surface`], a bottom-to-top list of decorated
//! [`Window`]s, focus state and a [`DamageTracker`]. Mutations add screen-space
//! damage; [`Compositor::render`] clears only the damaged rectangles, repaints
//! the visible windows clipped to each rectangle, and returns the damage list
//! consumed by the backend. Copying is opaque: there is no alpha, blur or
//! shader path.
//!
//! The same code runs in host tests, in the kernel and in a future userland
//! DRM compositor. The backend only has to copy [`Compositor::screen`] into a
//! dumb buffer (respecting the pitch) and issue a page flip.

mod editor;
mod monitor;
mod surface;
mod terminal;
#[cfg(test)]
mod tests;
mod text_draw;
mod window;

pub use editor::Editor;
pub use monitor::{DEFAULT_MONITOR_LINES, Monitor};
pub use surface::{Color, Surface};
pub use terminal::{DEFAULT_SCROLLBACK_LINES, TERMINAL_TAB_WIDTH, Terminal};
pub use text_draw::{TEXT_CELL_WIDTH, TEXT_LINE_HEIGHT, draw_text, draw_text_unwrapped};
pub use window::{TITLE_BAR_HEIGHT, WINDOW_BORDER, Window, WindowStyle, client_rect};

use alloc::vec::Vec;

use crate::damage::{DamageList, DamageTracker};
use crate::font::{GLYPH_HEIGHT, GLYPH_WIDTH};
use crate::rect::Rect;

/// A software compositor with z-ordered, decorated windows.
pub struct Compositor {
    width: u32,
    height: u32,
    screen: Surface,
    windows: Vec<Window>,
    damage: DamageTracker,
    focused: Option<u32>,
    background: Color,
}

impl Compositor {
    /// Creates a black screen of `width × height` pixels.
    pub fn new(width: u32, height: u32) -> Self {
        Self::with_background(width, height, 0)
    }

    /// Creates a screen filled with `background`.
    pub fn with_background(width: u32, height: u32, background: Color) -> Self {
        let mut screen = Surface::new(width, height);
        screen.fill(background);
        Self {
            width,
            height,
            screen,
            windows: Vec::new(),
            damage: DamageTracker::new(),
            focused: None,
            background,
        }
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The composed screen surface.
    pub fn screen(&self) -> &Surface {
        &self.screen
    }

    /// Visible windows in bottom-to-top order.
    pub fn windows(&self) -> &[Window] {
        &self.windows
    }

    /// Focused window id, if any.
    pub const fn focused(&self) -> Option<u32> {
        self.focused
    }

    pub const fn background(&self) -> Color {
        self.background
    }

    /// Number of pending damage rectangles (coalesced).
    pub fn pending_damage(&self) -> usize {
        self.damage.len()
    }

    /// Replaces the screen background and marks the whole screen dirty.
    pub fn set_background(&mut self, background: Color) {
        self.background = background;
        self.add_damage(self.screen_rect());
    }

    /// Adds `window` on top of the z-order and damages its frame.
    pub fn add_window(&mut self, window: Window) -> usize {
        self.add_damage(window.rect);
        self.windows.push(window);
        self.windows.len() - 1
    }

    /// Removes a window by id, returning it after damaging its old frame.
    pub fn remove_window(&mut self, id: u32) -> Option<Window> {
        let index = self.windows.iter().position(|window| window.id == id)?;
        let window = self.windows.remove(index);
        self.add_damage(window.rect);
        if self.focused == Some(id) {
            self.focused = None;
        }
        Some(window)
    }

    /// Finds a window by id.
    pub fn window(&self, id: u32) -> Option<&Window> {
        self.windows.iter().find(|window| window.id == id)
    }

    /// Mutable window access that damages the full frame before returning.
    ///
    /// Direct field edits are allowed; callers that only change a client
    /// sub-rectangle should prefer [`Self::damage_window_rect`].
    pub fn window_mut(&mut self, id: u32) -> Option<&mut Window> {
        let index = self.windows.iter().position(|window| window.id == id)?;
        let rect = self.clip(self.windows[index].rect);
        self.damage.add(rect);
        self.windows.get_mut(index)
    }

    /// Marks the full frame of a window dirty.
    pub fn damage_window(&mut self, id: u32) {
        let rect = self.window(id).map(|window| window.rect);
        if let Some(rect) = rect {
            self.add_damage(rect);
        }
    }

    /// Marks a client-relative rectangle dirty.
    ///
    /// `rect` uses the window surface's top-left as origin and is clipped to
    /// the client area before translation to screen coordinates.
    pub fn damage_window_rect(&mut self, id: u32, rect: Rect) {
        let Some(window) = self.window(id) else {
            return;
        };
        let client = window.client_rect();
        let content = Rect::new(0, 0, client.w, client.h);
        let Some(local) = rect.intersect(content) else {
            return;
        };
        let screen = Rect::new(
            client.x.saturating_add(local.x),
            client.y.saturating_add(local.y),
            local.w,
            local.h,
        );
        self.add_damage(screen);
    }

    /// Adds an arbitrary screen-space rectangle to the damage list.
    pub fn damage_screen(&mut self, rect: Rect) {
        self.add_damage(rect);
    }

    /// Moves a window, damaging both the old and the new frame.
    pub fn move_window(&mut self, id: u32, x: i32, y: i32) -> bool {
        let Some(index) = self.windows.iter().position(|window| window.id == id) else {
            return false;
        };
        let old = self.windows[index].rect;
        if old.x == x && old.y == y {
            return true;
        }
        let new = Rect::new(x, y, old.w, old.h);
        self.windows[index].rect = new;
        self.add_damage(old);
        self.add_damage(new);
        true
    }

    /// Resizes a window's outer rectangle and client surface.
    ///
    /// Zero dimensions are rejected. Both the old and the new frame are
    /// damaged; the overlapping client pixels are preserved.
    pub fn resize_window(&mut self, id: u32, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 {
            return false;
        }
        let Some(index) = self.windows.iter().position(|window| window.id == id) else {
            return false;
        };
        let old = self.windows[index].rect;
        if old.w == width && old.h == height {
            return true;
        }
        if !self.windows[index].resize(width, height) {
            return false;
        }
        let new = self.windows[index].rect;
        self.add_damage(old);
        self.add_damage(new);
        true
    }

    /// Moves a window to the top of the z-order.
    pub fn raise_window(&mut self, id: u32) -> bool {
        let Some(index) = self.windows.iter().position(|window| window.id == id) else {
            return false;
        };
        if index + 1 == self.windows.len() {
            return true;
        }
        let window = self.windows.remove(index);
        self.add_damage(window.rect);
        self.windows.push(window);
        true
    }

    /// Focuses a window; the focus highlight is drawn on the next render.
    ///
    /// Focus does not change the z-order; call [`Self::raise_window`] first if
    /// the caller wants focus-on-raise behaviour.
    pub fn focus_window(&mut self, id: u32) -> bool {
        if self.window(id).is_none() {
            return false;
        }
        if self.focused == Some(id) {
            return true;
        }
        let old_rect = self
            .focused
            .and_then(|old| self.window(old))
            .map(|w| w.rect);
        if let Some(rect) = old_rect {
            self.add_damage(rect);
        }
        self.focused = Some(id);
        let new_rect = self.window(id).map(|w| w.rect);
        if let Some(rect) = new_rect {
            self.add_damage(rect);
        }
        true
    }

    /// Clears the focus highlight.
    pub fn clear_focus(&mut self) -> bool {
        let Some(old) = self.focused.take() else {
            return false;
        };
        let rect = self.window(old).map(|window| window.rect);
        if let Some(rect) = rect {
            self.add_damage(rect);
        }
        true
    }

    /// Shows or hides a window, damaging its frame.
    pub fn set_visible(&mut self, id: u32, visible: bool) -> bool {
        let Some(index) = self.windows.iter().position(|window| window.id == id) else {
            return false;
        };
        if self.windows[index].visible == visible {
            return true;
        }
        self.windows[index].visible = visible;
        let rect = self.windows[index].rect;
        if !visible && self.focused == Some(id) {
            self.focused = None;
        }
        self.add_damage(rect);
        true
    }

    /// Topmost visible window containing a screen point.
    pub fn window_at(&self, x: i32, y: i32) -> Option<u32> {
        self.windows
            .iter()
            .rev()
            .find(|window| window.visible && window.rect.contains(x, y))
            .map(|window| window.id)
    }

    /// Repaints only the pending damage and returns it.
    ///
    /// Each damaged rectangle is cleared to [`Self::background`] and every
    /// visible window is re-copied clipped to that rectangle. The returned
    /// list is exactly the coalesced damage for this frame; a second call
    /// without mutations returns an empty list.
    pub fn render(&mut self) -> DamageList {
        let damage = self.damage.take();
        for rect in damage.iter() {
            self.screen.fill_rect(rect, self.background);
            let focused = self.focused;
            for window in &self.windows {
                if window.visible {
                    paint_window(&mut self.screen, window, focused == Some(window.id), rect);
                }
            }
        }
        damage
    }

    /// Renders and copies the screen into a caller slice (legacy helper).
    ///
    /// `out` is row-major with `width` pixels per row. Damage is returned even
    /// if `out` is too short.
    pub fn compose(&mut self, out: &mut [Color]) -> DamageList {
        let damage = self.render();
        let _ = self.screen.copy_to_stride(out, self.width as usize);
        damage
    }

    /// Copies the screen into `dst` with an explicit stride in pixels.
    ///
    /// This is the seam used by the DRM path: a dumb buffer has
    /// `pitch = align_up(width * 4, 64)` bytes, so the pixel stride is
    /// `pitch / 4`. Returns `false` if the destination is too small.
    pub fn copy_screen_to(&self, dst: &mut [Color], stride_pixels: usize) -> bool {
        self.screen.copy_to_stride(dst, stride_pixels)
    }

    /// Renders, then copies the screen into a destination surface.
    ///
    /// The destination is resized to the screen geometry when necessary.
    pub fn render_to_surface(&mut self, dst: &mut Surface) -> DamageList {
        let damage = self.render();
        if dst.width() != self.width || dst.height() != self.height {
            dst.resize(self.width, self.height);
        }
        dst.blit(&self.screen, self.screen.bounds(), 0, 0);
        damage
    }

    fn screen_rect(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    fn clip(&self, rect: Rect) -> Rect {
        rect.intersect(self.screen_rect())
            .unwrap_or(Rect::new(0, 0, 0, 0))
    }

    fn add_damage(&mut self, rect: Rect) {
        let clipped = self.clip(rect);
        self.damage.add(clipped);
    }
}

fn paint_window(target: &mut Surface, window: &Window, focused: bool, clip: Rect) {
    let style = window.style;
    let Some(frame) = window.rect.intersect(clip) else {
        return;
    };
    target.fill_rect(frame, style.border_for(focused));

    let inner = window.inner_rect();
    if let Some(inner_clip) = inner.intersect(clip) {
        target.fill_rect(inner_clip, style.title_background_for(focused));
    }

    let client = window.client_rect();
    if let Some(visible) = client.intersect(clip) {
        target.fill_rect(visible, style.background);
        let source = Rect::new(
            visible.x - client.x,
            visible.y - client.y,
            visible.w,
            visible.h,
        );
        target.blit(&window.surface, source, client.x, client.y);
    }

    let title_area = Rect::new(inner.x, inner.y, inner.w, style.title_height);
    if !window.title.is_empty()
        && style.title_height >= GLYPH_HEIGHT
        && let Some(title_clip) = title_area.intersect(clip)
    {
        let offset = (style.title_height - GLYPH_HEIGHT) / 2;
        let y = inner.y.saturating_add(offset as i32);
        draw_text_unwrapped(
            target,
            inner.x.saturating_add(GLYPH_WIDTH as i32 / 2),
            y,
            title_clip,
            &window.title,
            style.title_foreground_for(focused),
            style.title_background_for(focused),
        );
    }
}

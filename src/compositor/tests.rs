use super::*;

fn red() -> Color {
    0x00ff_0000
}

fn blue() -> Color {
    0x0000_00ff
}

fn pattern_compositor() -> Compositor {
    let mut compositor = Compositor::with_background(64, 48, 0x0011_1111);
    let mut bottom = Window::with_title(1, Rect::new(2, 2, 40, 32), "bottom");
    bottom.surface.fill(red());
    bottom.surface.put_pixel(0, 0, blue());
    let mut top = Window::with_title(2, Rect::new(20, 12, 40, 32), "top");
    top.surface.fill(blue());
    top.surface.put_pixel(3, 3, red());
    compositor.add_window(bottom);
    compositor.add_window(top);
    compositor.render();
    compositor
}

#[test]
fn z_order_raise_and_focus() {
    let mut compositor = Compositor::new(48, 40);
    let mut bottom = Window::bare(1, Rect::new(0, 0, 30, 30));
    bottom.surface.fill(red());
    let mut top = Window::bare(2, Rect::new(5, 5, 30, 30));
    top.surface.fill(blue());
    compositor.add_window(bottom);
    compositor.add_window(top);
    compositor.render();
    assert_eq!(compositor.screen().pixel(8, 8), Some(blue()));

    assert!(compositor.raise_window(1));
    compositor.render();
    assert_eq!(compositor.screen().pixel(8, 8), Some(red()));
    assert!(compositor.raise_window(1));
    assert!(!compositor.raise_window(9));

    let mut focused = Window::with_title(3, Rect::new(0, 0, 40, 40), "");
    focused.surface.fill(0);
    compositor.add_window(focused);
    assert!(compositor.focus_window(3));
    assert_eq!(compositor.focused(), Some(3));
    compositor.render();
    let style = WindowStyle::DEFAULT;
    assert_eq!(compositor.screen().pixel(0, 0), Some(style.border_focused));
    assert!(compositor.clear_focus());
    compositor.render();
    assert_eq!(compositor.screen().pixel(0, 0), Some(style.border_color));
    assert!(!compositor.clear_focus());
}

#[test]
fn clipping_at_screen_edges() {
    let mut compositor = Compositor::new(10, 10);
    let mut left = Window::bare(1, Rect::new(-3, -2, 8, 8));
    left.surface.fill(red());
    compositor.add_window(left);
    let damage = compositor.render();
    assert_eq!(damage.len(), 1);
    assert_eq!(damage.bounding_box(), Some(Rect::new(0, 0, 5, 6)));
    assert_eq!(compositor.screen().pixel(0, 0), Some(red()));
    assert_eq!(compositor.screen().pixel(4, 5), Some(red()));
    assert_eq!(compositor.screen().pixel(5, 0), Some(0));

    let mut right = Window::bare(2, Rect::new(8, 8, 8, 8));
    right.surface.fill(blue());
    compositor.add_window(right);
    let damage = compositor.render();
    assert_eq!(damage.bounding_box(), Some(Rect::new(8, 8, 2, 2)));
    assert_eq!(compositor.screen().pixel(9, 9), Some(blue()));
}

#[test]
fn move_resize_damages_old_and_new_frames() {
    let mut compositor = Compositor::new(100, 80);
    let mut window = Window::bare(1, Rect::new(10, 10, 20, 20));
    window.surface.fill(red());
    compositor.add_window(window);
    compositor.render();

    assert!(compositor.move_window(1, 60, 50));
    let damage = compositor.render();
    assert_eq!(damage.len(), 2);
    let old = Rect::new(10, 10, 20, 20);
    let new = Rect::new(60, 50, 20, 20);
    assert!(damage.iter().any(|rect| rect == old));
    assert!(damage.iter().any(|rect| rect == new));
    assert_eq!(compositor.screen().pixel(15, 15), Some(0));
    assert_eq!(compositor.screen().pixel(65, 55), Some(red()));
    assert!(!damage.iter().any(|rect| rect.area() == 100 * 80));

    assert!(compositor.resize_window(1, 40, 30));
    let damage = compositor.render();
    assert_eq!(damage.bounding_box(), Some(Rect::new(60, 50, 40, 30)));
    assert_eq!(compositor.screen().pixel(65, 55), Some(red()));
    assert_eq!(compositor.screen().pixel(85, 60), Some(0));
    assert!(!compositor.resize_window(1, 0, 10));
}

#[test]
fn damage_merges_and_is_not_full_screen() {
    let mut compositor = Compositor::with_background(100, 100, 9);
    let mut first = Window::bare(1, Rect::new(0, 0, 10, 10));
    first.surface.fill(1);
    let mut second = Window::bare(2, Rect::new(50, 50, 10, 10));
    second.surface.fill(2);
    compositor.add_window(first);
    compositor.add_window(second);
    let damage = compositor.render();
    assert_eq!(damage.len(), 2);
    assert_eq!(compositor.screen().pixel(99, 0), Some(9));
    let damaged_area: u64 = damage.iter().map(Rect::area).sum();
    assert!(damaged_area < 100 * 100);

    compositor.damage_window_rect(1, Rect::new(2, 2, 4, 4));
    let damage = compositor.render();
    assert_eq!(damage.len(), 1);
    assert_eq!(damage.bounding_box(), Some(Rect::new(2, 2, 4, 4)));
    assert!(compositor.render().is_empty());
    assert_eq!(compositor.pending_damage(), 0);

    let mut overlap = Window::bare(3, Rect::new(5, 5, 10, 10));
    overlap.surface.fill(3);
    compositor.add_window(overlap);
    let damage = compositor.render();
    assert_eq!(damage.len(), 1);
    assert_eq!(damage.bounding_box(), Some(Rect::new(5, 5, 10, 10)));
}

#[test]
fn decorations_and_title_glyph_spot_check() {
    let mut compositor = Compositor::new(100, 50);
    let mut window = Window::with_title(1, Rect::new(10, 10, 80, 40), "Hi");
    window.surface.fill(0x0022_2222);
    compositor.add_window(window);
    assert!(compositor.focus_window(1));
    compositor.render();

    let style = WindowStyle::DEFAULT;
    assert_eq!(
        compositor.screen().pixel(10, 10),
        Some(style.border_focused)
    );
    assert_eq!(
        compositor.screen().pixel(11, 11),
        Some(style.title_background_focused)
    );
    assert_eq!(compositor.screen().pixel(11, 27), Some(0x0022_2222));
    // 'H' row 2 is 0x42 (bits 1 and 6); text origin is (15, 11).
    assert_eq!(
        compositor.screen().pixel(16, 13),
        Some(style.title_foreground_focused)
    );
    assert_eq!(
        compositor.screen().pixel(15, 13),
        Some(style.title_background_focused)
    );

    assert!(compositor.clear_focus());
    compositor.render();
    assert_eq!(compositor.screen().pixel(10, 10), Some(style.border_color));
    assert_eq!(
        compositor.screen().pixel(16, 13),
        Some(style.title_foreground)
    );
}

#[test]
fn render_is_deterministic_and_idempotent() {
    let mut first = pattern_compositor();
    let before = first.screen().pixels().to_vec();
    let damage = first.render();
    assert!(damage.is_empty());
    assert_eq!(first.screen().pixels(), before.as_slice());

    let mut second = pattern_compositor();
    assert_eq!(second.screen().pixels(), before.as_slice());

    let mut target = Surface::new(8, 8);
    let damage = second.render_to_surface(&mut target);
    assert!(damage.is_empty());
    assert_eq!(target.width(), second.width());
    assert_eq!(target.height(), second.height());
    assert_eq!(target.pixels(), second.screen().pixels());
}

#[test]
fn remove_and_visibility_repaint_background() {
    let mut compositor = Compositor::with_background(30, 20, 7);
    let mut window = Window::bare(1, Rect::new(2, 3, 10, 10));
    window.surface.fill(1);
    compositor.add_window(window);
    compositor.focus_window(1);
    compositor.render();
    assert_eq!(compositor.window_at(5, 5), Some(1));

    assert!(compositor.set_visible(1, false));
    assert_eq!(compositor.focused(), None);
    assert_eq!(compositor.window_at(5, 5), None);
    let damage = compositor.render();
    assert_eq!(damage.bounding_box(), Some(Rect::new(2, 3, 10, 10)));
    assert_eq!(compositor.screen().pixel(5, 5), Some(7));

    assert!(compositor.set_visible(1, true));
    compositor.render();
    assert_eq!(compositor.screen().pixel(5, 5), Some(1));
    let removed = compositor.remove_window(1);
    assert!(removed.is_some());
    compositor.render();
    assert_eq!(compositor.screen().pixel(5, 5), Some(7));
    assert!(compositor.remove_window(1).is_none());
}

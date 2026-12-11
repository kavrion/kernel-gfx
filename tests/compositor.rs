//! Host integration tests for the F4.3 software compositor.
//!
//! The tests exercise the public API a future userland DRM compositor will
//! use: create a screen, add decorated windows, render terminal/editor/monitor
//! widgets into their client surfaces, feed bytes, render damage, and copy the
//! screen into a pitch-aligned dumb buffer.

use kernel_gfx::Rect;
use kernel_gfx::compositor::{Compositor, Editor, Monitor, Terminal, Window};
use kernel_gfx::drm::dumb_pitch;

const FG: u32 = 0x00e8_e8e8;
const BG: u32 = 0x0008_0a10;
const CURSOR: u32 = 0x00ff_8030;

#[test]
fn screen_to_pitch_aligned_dumb_buffer() {
    let width = 401u32;
    let height = 300u32;
    let mut compositor = Compositor::with_background(width, height, BG);

    let mut terminal = Terminal::with_prompt(40, 8, "> ");
    terminal.feed(b"hello\r\n");
    let mut term_window = Window::with_title(1, Rect::new(4, 4, 340, 160), "term");
    terminal.render(&mut term_window.surface, FG, 0, CURSOR);
    compositor.add_window(term_window);

    let mut editor = Editor::new();
    editor.insert_str("edit me");
    let mut editor_window = Window::with_title(2, Rect::new(200, 170, 180, 100), "editor");
    editor.render(&mut editor_window.surface, FG, 0, CURSOR);
    compositor.add_window(editor_window);

    let mut monitor = Monitor::new();
    assert!(monitor.set_line(0, "cpu 12%"));
    assert!(monitor.set_line(1, "mem 3.1 GiB"));
    let mut monitor_window = Window::with_title(3, Rect::new(4, 170, 150, 80), "monitor");
    monitor.render(&mut monitor_window.surface, FG, 0);
    compositor.add_window(monitor_window);

    let damage = compositor.render();
    assert!(!damage.is_empty());
    assert!(
        damage
            .iter()
            .all(|rect| rect != Rect::new(0, 0, width, height))
    );
    let screen = compositor.screen().pixels().to_vec();

    let pitch = dumb_pitch(width).expect("valid pitch");
    assert_eq!(pitch, 1664);
    let stride = (pitch / 4) as usize;
    let mut dumb = vec![0u32; (height as usize - 1) * stride + width as usize];
    assert!(compositor.copy_screen_to(&mut dumb, stride));

    for row in 0..height as usize {
        let source = &screen[row * width as usize..(row + 1) * width as usize];
        let target = &dumb[row * stride..row * stride + width as usize];
        assert_eq!(source, target, "row {row} mismatch");
    }
    assert!(dumb[width as usize..stride].iter().all(|&pixel| pixel == 0));
    assert!(!compositor.copy_screen_to(&mut dumb[..16], stride));
}

#[test]
fn widgets_render_into_window_surfaces() {
    let mut compositor = Compositor::new(300, 40);

    let mut terminal = Terminal::new(8, 2);
    terminal.feed(b"Hi");
    let mut terminal_window = Window::bare(1, Rect::new(0, 0, 64, 32));
    terminal.render(&mut terminal_window.surface, 1, 0, 2);
    compositor.add_window(terminal_window);

    let mut editor = Editor::new();
    editor.insert_str("A");
    let mut editor_window = Window::bare(2, Rect::new(80, 0, 64, 32));
    editor.render(&mut editor_window.surface, 3, 0, 4);
    compositor.add_window(editor_window);

    let mut monitor = Monitor::new();
    assert!(monitor.set_line(0, "C"));
    let mut monitor_window = Window::bare(3, Rect::new(160, 0, 80, 32));
    monitor.render(&mut monitor_window.surface, 5, 0);
    compositor.add_window(monitor_window);

    let damage = compositor.render();
    assert!(damage.iter().all(|rect| rect != Rect::new(0, 0, 300, 40)));

    // 'H' row 2 is 0x42: bits 1 and 6 are foreground.
    assert_eq!(compositor.screen().pixel(1, 2), Some(1));
    assert_eq!(compositor.screen().pixel(6, 2), Some(1));
    // Terminal cursor cell is at (2, 0), so pixels 16..23 are the cursor.
    assert_eq!(compositor.screen().pixel(20, 0), Some(2));
    // 'A' row 2 is 0x3c; the editor window starts at x = 80.
    assert_eq!(compositor.screen().pixel(82, 2), Some(3));
    // 'C' row 2 is 0x3c; the monitor pads its text by four pixels.
    assert_eq!(compositor.screen().pixel(166, 6), Some(5));
    assert_eq!(compositor.screen().pixel(250, 20), Some(0));
}

#[test]
fn terminal_editor_and_monitor_public_flow() {
    let mut terminal = Terminal::new(4, 2);
    terminal.feed(b"a\r\nb\r\nc");
    assert_eq!(terminal.scrollback_len(), 1);
    assert_eq!(terminal.scrollback_line(0), Some(&b"a   "[..]));
    assert_eq!(terminal.cell(0, 0), Some(b'b'));
    assert_eq!(terminal.cell(0, 1), Some(b'c'));
    assert_eq!(terminal.cursor(), (1, 1));

    let mut editor = Editor::new();
    editor.insert_str("abc");
    assert!(editor.left());
    assert!(editor.backspace());
    assert_eq!(editor.current_line(), b"ac");
    editor.end();
    editor.insert_newline();
    editor.insert_str("d");
    assert_eq!(editor.line_count(), 2);
    assert_eq!(editor.line(1), Some(&b"d"[..]));
    assert!(editor.up());
    assert_eq!(editor.cursor(), (0, 1));

    let mut monitor = Monitor::with_capacity(2);
    assert!(monitor.set_line(0, "cpu 1%"));
    assert!(monitor.set_line(1, "uptime 1m"));
    assert!(!monitor.set_line(2, "overflow"));
    assert_eq!(monitor.len(), 2);
    assert_eq!(monitor.line(1), Some("uptime 1m"));
}

#[test]
fn screen_surface_is_stable_between_identical_runs() {
    fn build() -> Compositor {
        let mut compositor = Compositor::with_background(120, 60, BG);
        let mut terminal = Terminal::with_prompt(10, 3, "$ ");
        terminal.feed(b"run\r\nok\r\n");
        let mut window = Window::with_title(1, Rect::new(2, 2, 100, 50), "shell");
        terminal.render(&mut window.surface, FG, 0, CURSOR);
        compositor.add_window(window);
        compositor.render();
        compositor
    }

    let first = build();
    let second = build();
    assert_eq!(first.screen().pixels(), second.screen().pixels());

    let mut destination = kernel_gfx::Surface::new(1, 1);
    let mut third = build();
    let damage = third.render_to_surface(&mut destination);
    assert!(damage.is_empty());
    assert_eq!(destination.width(), 120);
    assert_eq!(destination.height(), 60);
    assert_eq!(destination.pixels(), first.screen().pixels());
}

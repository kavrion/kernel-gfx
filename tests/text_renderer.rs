//! Host tests for the embedded font and the pure text grid.

use kernel_gfx::font::{
    self, FALLBACK_CHAR, FIRST_CHAR, FONT_8X16, GLYPH_BYTES, GLYPH_COUNT, LAST_CHAR,
};
use kernel_gfx::{GridError, MAX_COLS, MAX_ROWS, TextGrid};

fn row(grid: &TextGrid, row: u32) -> &[u8] {
    grid.row_cells(row).expect("row in bounds")
}

#[test]
fn font_covers_printable_ascii() {
    assert_eq!(GLYPH_COUNT, 95);
    assert_eq!(FONT_8X16.len(), GLYPH_COUNT);
    assert_eq!(GLYPH_BYTES, 16);
    assert_eq!(FIRST_CHAR, 0x20);
    assert_eq!(LAST_CHAR, 0x7E);
    for code in FIRST_CHAR..=LAST_CHAR {
        assert!(font::is_printable(code));
        let glyph = font::glyph(code);
        assert_eq!(glyph.len(), GLYPH_BYTES);
        assert_eq!(glyph, &FONT_8X16[(code - FIRST_CHAR) as usize]);
    }
    assert_eq!(font::glyph(b' '), &[0u8; GLYPH_BYTES]);
    assert_ne!(font::glyph(b'A'), font::glyph(b' '));
    assert_ne!(font::glyph(b'~'), font::glyph(b' '));
}

#[test]
fn font_falls_back_for_non_ascii() {
    let fallback = font::glyph(FALLBACK_CHAR);
    assert_eq!(font::glyph(0x00), fallback);
    assert_eq!(font::glyph(0x1F), fallback);
    assert_eq!(font::glyph(0x7F), fallback);
    assert_eq!(font::glyph(0x80), fallback);
    assert_eq!(font::glyph(0xFF), fallback);
    assert_eq!(font::FALLBACK_GLYPH, *fallback);
    assert!(!font::is_printable(0x1F));
    assert!(!font::is_printable(0x7F));
}

#[test]
fn cr_lf_bs_and_tab_controls() {
    let mut grid = TextGrid::new(16, 3).unwrap();
    grid.print("AB\x08C\rD");
    assert_eq!(row(&grid, 0), b"DC              ");
    assert_eq!(grid.cursor(), (1, 0));

    let mut grid = TextGrid::new(8, 3).unwrap();
    grid.print("ab\ncd");
    assert_eq!(row(&grid, 0), b"ab      ");
    assert_eq!(row(&grid, 1), b"cd      ");
    assert_eq!(grid.cursor(), (2, 1));

    grid.print("\rZ");
    assert_eq!(row(&grid, 1), b"Zd      ");
    assert_eq!(grid.cursor(), (1, 1));

    grid.print("\x08\x08\x08");
    assert_eq!(grid.cursor(), (0, 1));

    let mut grid = TextGrid::new(16, 2).unwrap();
    grid.print("\tX\t");
    assert_eq!(row(&grid, 0), b"        X       ");
    assert_eq!(grid.cursor(), (0, 1));
}

#[test]
fn wraps_at_column_limit_and_scrolls() {
    let mut grid = TextGrid::new(4, 2).unwrap();
    grid.print("abcde");
    assert_eq!(row(&grid, 0), b"abcd");
    assert_eq!(row(&grid, 1), b"e   ");
    assert_eq!(grid.cursor(), (1, 1));

    let mut grid = TextGrid::new(4, 2).unwrap();
    grid.print("a\nb\nc");
    assert_eq!(row(&grid, 0), b"b   ");
    assert_eq!(row(&grid, 1), b"c   ");
    assert_eq!(grid.cursor(), (1, 1));

    grid.print("defg");
    assert_eq!(row(&grid, 0), b"cdef");
    assert_eq!(row(&grid, 1), b"g   ");
    assert_eq!(grid.cursor(), (1, 1));
}

#[test]
fn ansi_clear_home_position_and_erase() {
    let mut grid = TextGrid::new(8, 4).unwrap();
    grid.print("hello");
    assert_eq!(grid.cursor(), (5, 0));
    grid.print("\x1b[2J");
    assert_eq!(grid.cursor(), (5, 0));
    assert!(grid.cells().iter().all(|&cell| cell == b' '));

    grid.print("\x1b[H");
    assert_eq!(grid.cursor(), (0, 0));
    grid.print("\x1b[3;4H");
    assert_eq!(grid.cursor(), (3, 2));
    grid.print("\x1b[99;99H");
    assert_eq!(grid.cursor(), (7, 3));
    grid.print("\x1b[f");
    assert_eq!(grid.cursor(), (0, 0));

    grid.print("abcdef");
    grid.print("\x1b[1;3H");
    assert_eq!(grid.cursor(), (2, 0));
    grid.print("\x1b[K");
    assert_eq!(row(&grid, 0), b"ab      ");

    grid.print("\x1b[2;1H\x1b[2K");
    assert_eq!(row(&grid, 1), b"        ");
    assert_eq!(row(&grid, 0), b"ab      ");
}

#[test]
fn ansi_parser_survives_split_writes() {
    let mut grid = TextGrid::new(8, 2).unwrap();
    grid.write_bytes(b"abc\x1b[");
    grid.write_bytes(b"2");
    grid.write_bytes(b"J");
    assert!(grid.cells().iter().all(|&cell| cell == b' '));
    assert_eq!(grid.cursor(), (3, 0));

    grid.write_bytes(b"x\x1b[");
    grid.write_bytes(b"2;");
    grid.write_bytes(b"5H");
    assert_eq!(grid.cursor(), (4, 1));
    grid.print("y");
    assert_eq!(grid.cell(4, 1), Some(b'y'));

    grid.write_bytes(b"\x1b");
    grid.write_bytes(b"Z");
    assert_eq!(grid.cursor(), (5, 1));
}

#[test]
fn ansi_consumes_sgr_and_unknown_sequences() {
    let mut grid = TextGrid::new(16, 2).unwrap();
    grid.print("\x1b[1;31mX\x1b[?25lY\x1b[5Z");
    assert_eq!(row(&grid, 0), b"XY              ");
    assert_eq!(grid.cursor(), (2, 0));

    grid.print("\x1b[m\x1b[0;0H");
    assert_eq!(grid.cursor(), (0, 0));
}

#[test]
fn non_ascii_bytes_become_fallback_cells() {
    let mut grid = TextGrid::new(8, 2).unwrap();
    grid.write_bytes(&[0xFF, 0x80, b'Z']);
    assert_eq!(grid.cell(0, 0), Some(FALLBACK_CHAR));
    assert_eq!(grid.cell(1, 0), Some(FALLBACK_CHAR));
    assert_eq!(grid.cell(2, 0), Some(b'Z'));
    assert_eq!(grid.cursor(), (3, 0));

    grid.write_bytes(&[0x00, 0x01]);
    assert_eq!(grid.cursor(), (3, 0));
}

#[test]
fn geometry_is_capped() {
    assert_eq!(TextGrid::new(0, 1).err(), Some(GridError::ZeroColumns));
    assert_eq!(TextGrid::new(1, 0).err(), Some(GridError::ZeroRows));
    assert_eq!(
        TextGrid::new(MAX_COLS + 1, 1).err(),
        Some(GridError::ColumnsAboveLimit)
    );
    assert_eq!(
        TextGrid::new(1, MAX_ROWS + 1).err(),
        Some(GridError::RowsAboveLimit)
    );

    let grid = TextGrid::new(MAX_COLS, MAX_ROWS).unwrap();
    assert_eq!(grid.columns(), MAX_COLS);
    assert_eq!(grid.rows(), MAX_ROWS);
    assert_eq!(grid.cells().len(), MAX_COLS as usize * MAX_ROWS as usize);
    assert_eq!(grid.cell(MAX_COLS, 0), None);
    assert_eq!(grid.cell(0, MAX_ROWS), None);
    assert_eq!(grid.row_cells(MAX_ROWS), None);
}

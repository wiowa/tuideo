//! Terminal sizing and aspect-ratio-preserving fit.

/// How many video pixels map to a single terminal character cell.
#[derive(Copy, Clone, Debug)]
pub struct CharCell {
    pub px_per_char_x: u32,
    pub px_per_char_y: u32,
}

/// ASCII: one character per pixel, but terminal chars are ~2x taller than wide,
/// so we count 2 pixels of vertical resolution per character cell.
pub const ASCII_CELL: CharCell = CharCell {
    px_per_char_x: 1,
    px_per_char_y: 2,
};

/// Half-block: each character represents a stacked pair of pixels
/// (`▀` with separate top/bottom halves).
pub const BLOCK_CELL: CharCell = CharCell {
    px_per_char_x: 1,
    px_per_char_y: 2,
};

/// Braille: each character is a 2×4 grid of dots (U+2800..U+28FF).
pub const BRAILLE_CELL: CharCell = CharCell {
    px_per_char_x: 2,
    px_per_char_y: 4,
};

/// Returns `(cols, rows)` of character cells that fit a `src_w × src_h` frame
/// inside a `max_cols × max_rows` terminal area while preserving aspect ratio,
/// given the pixel-per-character ratio of `cell`.
pub fn fit_to_cells(
    src_w: u32,
    src_h: u32,
    max_cols: u16,
    max_rows: u16,
    cell: CharCell,
) -> (u16, u16) {
    if src_w == 0 || src_h == 0 || max_cols == 0 || max_rows == 0 {
        return (1, 1);
    }
    let max_px_w = u32::from(max_cols) * cell.px_per_char_x;
    let max_px_h = u32::from(max_rows) * cell.px_per_char_y;

    let scale_w = f64::from(max_px_w) / f64::from(src_w);
    let scale_h = f64::from(max_px_h) / f64::from(src_h);
    let scale = scale_w.min(scale_h);

    let px_w = (f64::from(src_w) * scale).max(f64::from(cell.px_per_char_x)) as u32;
    let px_h = (f64::from(src_h) * scale).max(f64::from(cell.px_per_char_y)) as u32;

    let cols = (px_w / cell.px_per_char_x).max(1) as u16;
    let rows = (px_h / cell.px_per_char_y).max(1) as u16;
    (cols, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_preserves_aspect_ratio_landscape() {
        // 1920x1080 (16:9) in a 200x50 terminal with 1x2 cells.
        let (cols, rows) = fit_to_cells(1920, 1080, 200, 50, ASCII_CELL);
        // Effective ratio in pixels: cols / (rows*2). Should be ≈ 16/9.
        let effective_ar = f64::from(cols) / (f64::from(rows) * 2.0);
        let src_ar = 1920.0 / 1080.0;
        assert!(
            (effective_ar - src_ar).abs() < 0.1,
            "got cols={cols} rows={rows}"
        );
        assert!(cols <= 200 && rows <= 50);
    }

    #[test]
    fn fit_clamps_to_one_minimum() {
        let (cols, rows) = fit_to_cells(0, 0, 80, 24, ASCII_CELL);
        assert_eq!((cols, rows), (1, 1));
    }
}

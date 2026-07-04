//! Unicode half-block rendering (monochrome).
//!
//! Each character cell encodes a vertical pair of pixels by thresholding
//! their luminance, picking one of `' '`, `▀`, `▄`, `█`. Color half-block
//! (`▀` with separate fg/bg colors) lands in phase 5.

use image::{imageops::FilterType, RgbImage};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::render::ascii::luminance;
use crate::render::canvas::{fit_to_cells, BLOCK_CELL};
use crate::render::color::rgb_to_color;
use crate::video::frame::Frame;

/// Half-block character used when rendering in color (fg = top, bg = bottom).
const HALF_BLOCK: char = '▀';

/// Default luminance cutoff: pixels above are rendered "on".
pub const DEFAULT_THRESHOLD: u8 = 128;

/// Picks the half-block character for a (top-on, bottom-on) pair.
#[inline]
pub fn pair_to_char(top_on: bool, bot_on: bool) -> char {
    match (top_on, bot_on) {
        (false, false) => ' ',
        (true, false) => '▀',
        (false, true) => '▄',
        (true, true) => '█',
    }
}

/// Renders `frame` as half-blocks into `buf`, fitting and centering inside `area`.
///
/// In color mode, every cell becomes `▀` with `fg = top pixel`, `bg = bottom`
/// — the `threshold` is ignored. In mono mode, falls back to the binary
/// `' '`/`▀`/`▄`/`█` mapping.
pub fn render_into_buffer(
    buf: &mut Buffer,
    area: Rect,
    frame: &Frame,
    threshold: u8,
    color: bool,
    truecolor: bool,
) {
    if area.width == 0 || area.height == 0 || frame.width == 0 || frame.height == 0 {
        return;
    }

    let (cols, rows) = fit_to_cells(
        frame.width,
        frame.height,
        area.width,
        area.height,
        BLOCK_CELL,
    );
    let target_w = u32::from(cols) * BLOCK_CELL.px_per_char_x;
    let target_h = u32::from(rows) * BLOCK_CELL.px_per_char_y;

    let Some(src) = RgbImage::from_raw(frame.width, frame.height, frame.data.clone()) else {
        return;
    };
    let resized = image::imageops::resize(&src, target_w, target_h, FilterType::Triangle);

    let x_off = area.x + area.width.saturating_sub(cols) / 2;
    let y_off = area.y + area.height.saturating_sub(rows) / 2;

    for cy in 0..rows {
        let y_top = u32::from(cy) * BLOCK_CELL.px_per_char_y;
        let y_bot = y_top + 1;
        for cx in 0..cols {
            let top = resized.get_pixel(u32::from(cx), y_top);
            let bot = resized.get_pixel(u32::from(cx), y_bot);
            let Some(cell) = buf.cell_mut((x_off + cx, y_off + cy)) else {
                continue;
            };
            if color {
                cell.set_char(HALF_BLOCK);
                cell.set_fg(rgb_to_color(top[0], top[1], top[2], truecolor));
                cell.set_bg(rgb_to_color(bot[0], bot[1], bot[2], truecolor));
            } else {
                let lum_top = luminance(top[0], top[1], top[2]);
                let lum_bot = luminance(bot[0], bot[1], bot[2]);
                cell.set_char(pair_to_char(lum_top > threshold, lum_bot > threshold));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_to_char_all_four_combinations() {
        assert_eq!(pair_to_char(false, false), ' ');
        assert_eq!(pair_to_char(true, false), '▀');
        assert_eq!(pair_to_char(false, true), '▄');
        assert_eq!(pair_to_char(true, true), '█');
    }
}

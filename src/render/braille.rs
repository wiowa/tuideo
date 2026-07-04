//! Pixel → Unicode braille mapping (2×4 cells, U+2800..U+28FF).

use image::{imageops::FilterType, RgbImage};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::render::ascii::luminance;
use crate::render::canvas::{fit_to_cells, BRAILLE_CELL};
use crate::render::color::rgb_to_color;
use crate::video::frame::Frame;

/// Default luminance cutoff: pixels above are "dot on".
pub const DEFAULT_THRESHOLD: u8 = 128;

const BASE: u32 = 0x2800;

/// Unicode dot index for each (x, y) position in a 2×4 braille cell.
///
/// Dot numbering (1..=8) per Unicode 6.0 braille:
///
/// ```text
/// 1 4
/// 2 5
/// 3 6
/// 7 8
/// ```
///
/// Stored as bit positions (dot N → bit N-1).
const BIT: [[u8; 4]; 2] = [
    // x = 0          x = 1
    [0, 1, 2, 6], // y = 0..3 for x=0  → dots 1,2,3,7
    [3, 4, 5, 7], // y = 0..3 for x=1  → dots 4,5,6,8
];

/// Returns the braille character whose dots match `bits[x][y]`.
#[inline]
pub fn braille_char(bits: [[bool; 4]; 2]) -> char {
    let mut mask: u32 = 0;
    for x in 0..2 {
        for y in 0..4 {
            if bits[x][y] {
                mask |= 1u32 << BIT[x][y];
            }
        }
    }
    char::from_u32(BASE + mask).unwrap_or(' ')
}

/// Renders `frame` as braille into `buf`, fitting and centering inside `area`.
///
/// When `color` is `true`, each cell's foreground is set to the average RGB
/// of its 8 source pixels.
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
        BRAILLE_CELL,
    );
    let target_w = u32::from(cols) * BRAILLE_CELL.px_per_char_x;
    let target_h = u32::from(rows) * BRAILLE_CELL.px_per_char_y;

    let Some(src) = RgbImage::from_raw(frame.width, frame.height, frame.data.clone()) else {
        return;
    };
    let resized = image::imageops::resize(&src, target_w, target_h, FilterType::Triangle);

    let x_off = area.x + area.width.saturating_sub(cols) / 2;
    let y_off = area.y + area.height.saturating_sub(rows) / 2;

    for cy in 0..rows {
        let px_y0 = u32::from(cy) * BRAILLE_CELL.px_per_char_y;
        for cx in 0..cols {
            let px_x0 = u32::from(cx) * BRAILLE_CELL.px_per_char_x;
            let mut bits = [[false; 4]; 2];
            let mut sum = [0u32; 3];
            for dx in 0..2u32 {
                for dy in 0..4u32 {
                    let p = resized.get_pixel(px_x0 + dx, px_y0 + dy);
                    let lum = luminance(p[0], p[1], p[2]);
                    bits[dx as usize][dy as usize] = lum > threshold;
                    if color {
                        sum[0] += u32::from(p[0]);
                        sum[1] += u32::from(p[1]);
                        sum[2] += u32::from(p[2]);
                    }
                }
            }
            if let Some(cell) = buf.cell_mut((x_off + cx, y_off + cy)) {
                cell.set_char(braille_char(bits));
                if color {
                    cell.set_fg(rgb_to_color(
                        (sum[0] / 8) as u8,
                        (sum[1] / 8) as u8,
                        (sum[2] / 8) as u8,
                        truecolor,
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_cell_is_blank_braille() {
        assert_eq!(braille_char([[false; 4]; 2]), '\u{2800}');
    }

    #[test]
    fn fully_filled_cell_is_max_braille() {
        assert_eq!(braille_char([[true; 4]; 2]), '\u{28FF}');
    }

    #[test]
    fn single_dot_1_is_u2801() {
        // Dot 1 = (x=0, y=0) → bit 0
        let mut bits = [[false; 4]; 2];
        bits[0][0] = true;
        assert_eq!(braille_char(bits), '\u{2801}');
    }

    #[test]
    fn single_dot_8_is_u2880() {
        // Dot 8 = (x=1, y=3) → bit 7 → mask 0x80
        let mut bits = [[false; 4]; 2];
        bits[1][3] = true;
        assert_eq!(braille_char(bits), '\u{2880}');
    }
}

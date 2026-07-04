//! Pixel → ASCII character mapping using a luminance ramp.

use image::{imageops::FilterType, Rgb, RgbImage};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::render::canvas::{fit_to_cells, ASCII_CELL};
use crate::render::color::rgb_to_color;
use crate::video::frame::Frame;

/// Short luminance ramp (10 chars), dark → bright.
pub const RAMP_SHORT: &str = " .:-=+*#%@";

/// Detailed luminance ramp (~70 chars), dark → bright.
// Available as a preset alongside `RAMP_SHORT`; exposed via `--charset` (phase 3+).
#[allow(dead_code)]
pub const RAMP_DETAILED: &str =
    r#" .'`^",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"#;

/// Computes ITU-R BT.601 luma (grayscale) from sRGB components.
#[inline]
pub fn luminance(r: u8, g: u8, b: u8) -> u8 {
    let l = 0.299_f32 * f32::from(r) + 0.587_f32 * f32::from(g) + 0.114_f32 * f32::from(b);
    l.round().clamp(0.0, 255.0) as u8
}

/// Maps a luminance `[0, 255]` to a character along `ramp` (dark → bright).
///
/// Returns `' '` for an empty ramp.
#[inline]
pub fn pixel_to_char(luminance: u8, ramp: &[char]) -> char {
    if ramp.is_empty() {
        return ' ';
    }
    let last = ramp.len() - 1;
    let idx = usize::from(luminance) * last / 255;
    ramp[idx.min(last)]
}

/// Renders `frame` as ASCII into `buf`, fitting and centering inside `area`.
///
/// When `color` is `true`, the average RGB of each cell's two pixels is
/// applied as the foreground color (truecolor when supported, xterm-256
/// otherwise).
pub fn render_into_buffer(
    buf: &mut Buffer,
    area: Rect,
    frame: &Frame,
    ramp: &[char],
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
        ASCII_CELL,
    );

    let target_w = u32::from(cols) * ASCII_CELL.px_per_char_x;
    let target_h = u32::from(rows) * ASCII_CELL.px_per_char_y;

    // Frame guarantees data.len() == width * height * 3 by construction.
    let Some(src) = RgbImage::from_raw(frame.width, frame.height, frame.data.clone()) else {
        return;
    };
    let resized: image::ImageBuffer<Rgb<u8>, Vec<u8>> =
        image::imageops::resize(&src, target_w, target_h, FilterType::Triangle);

    let x_off = area.x + area.width.saturating_sub(cols) / 2;
    let y_off = area.y + area.height.saturating_sub(rows) / 2;

    for cy in 0..rows {
        let y_top = u32::from(cy) * ASCII_CELL.px_per_char_y;
        let y_bot = y_top + 1;
        for cx in 0..cols {
            let top = resized.get_pixel(u32::from(cx), y_top);
            let bot = resized.get_pixel(u32::from(cx), y_bot);
            let lum_top = luminance(top[0], top[1], top[2]);
            let lum_bot = luminance(bot[0], bot[1], bot[2]);
            let lum = ((u16::from(lum_top) + u16::from(lum_bot)) / 2) as u8;
            let ch = pixel_to_char(lum, ramp);
            if let Some(cell) = buf.cell_mut((x_off + cx, y_off + cy)) {
                cell.set_char(ch);
                if color {
                    let r = ((u16::from(top[0]) + u16::from(bot[0])) / 2) as u8;
                    let g = ((u16::from(top[1]) + u16::from(bot[1])) / 2) as u8;
                    let b = ((u16::from(top[2]) + u16::from(bot[2])) / 2) as u8;
                    cell.set_fg(rgb_to_color(r, g, b, truecolor));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luminance_bounds() {
        assert_eq!(luminance(0, 0, 0), 0);
        assert_eq!(luminance(255, 255, 255), 255);
    }

    #[test]
    fn luminance_pure_green_is_brightest_of_primaries() {
        let r = luminance(255, 0, 0);
        let g = luminance(0, 255, 0);
        let b = luminance(0, 0, 255);
        assert!(g > r && r > b);
    }

    #[test]
    fn pixel_to_char_short_ramp_bounds() {
        let ramp: Vec<char> = RAMP_SHORT.chars().collect();
        assert_eq!(pixel_to_char(0, &ramp), ' ');
        assert_eq!(pixel_to_char(255, &ramp), '@');
    }

    #[test]
    fn pixel_to_char_short_ramp_midpoint_is_interior() {
        let ramp: Vec<char> = RAMP_SHORT.chars().collect();
        let c = pixel_to_char(128, &ramp);
        assert!(c != ' ' && c != '@', "got {c:?}");
    }

    #[test]
    fn pixel_to_char_empty_ramp() {
        assert_eq!(pixel_to_char(200, &[]), ' ');
    }
}

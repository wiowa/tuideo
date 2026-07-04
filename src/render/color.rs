//! ANSI color helpers: truecolor (24-bit) with xterm-256 fallback.

use ratatui::style::Color;

/// Returns `true` if the current terminal advertises 24-bit color via
/// the `COLORTERM` environment variable.
pub fn truecolor_supported() -> bool {
    std::env::var("COLORTERM")
        .map(|v| {
            let v = v.to_ascii_lowercase();
            v.contains("truecolor") || v.contains("24bit")
        })
        .unwrap_or(false)
}

/// Maps an sRGB triplet to a ratatui [`Color`], using truecolor when the
/// terminal supports it and falling back to the xterm 6×6×6 color cube
/// otherwise.
#[inline]
pub fn rgb_to_color(r: u8, g: u8, b: u8, truecolor: bool) -> Color {
    if truecolor {
        Color::Rgb(r, g, b)
    } else {
        Color::Indexed(rgb_to_xterm256(r, g, b))
    }
}

/// Quantizes (r,g,b) into the xterm 6×6×6 color cube (indices 16..=231).
///
/// Channel breakpoints are the midpoints between the cube levels
/// 0, 95, 135, 175, 215, 255.
pub fn rgb_to_xterm256(r: u8, g: u8, b: u8) -> u8 {
    16 + 36 * quantize_channel(r) + 6 * quantize_channel(g) + quantize_channel(b)
}

#[inline]
fn quantize_channel(c: u8) -> u8 {
    match c {
        0..=47 => 0,
        48..=114 => 1,
        115..=154 => 2,
        155..=194 => 3,
        195..=234 => 4,
        235..=255 => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xterm256_black_is_cube_origin() {
        assert_eq!(rgb_to_xterm256(0, 0, 0), 16);
    }

    #[test]
    fn xterm256_white_is_cube_end() {
        // 16 + 36*5 + 6*5 + 5 = 231
        assert_eq!(rgb_to_xterm256(255, 255, 255), 231);
    }

    #[test]
    fn xterm256_red_is_cube_red() {
        // 16 + 36*5 + 0 + 0 = 196
        assert_eq!(rgb_to_xterm256(255, 0, 0), 196);
    }

    #[test]
    fn xterm256_mid_gray_is_cube_center() {
        // 127 → quantize 2; 16 + 36*2 + 6*2 + 2 = 102
        assert_eq!(rgb_to_xterm256(127, 127, 127), 102);
    }

    #[test]
    fn rgb_to_color_truecolor_branch() {
        assert_eq!(rgb_to_color(10, 20, 30, true), Color::Rgb(10, 20, 30));
    }

    #[test]
    fn rgb_to_color_indexed_branch() {
        assert_eq!(rgb_to_color(0, 0, 0, false), Color::Indexed(16));
    }
}

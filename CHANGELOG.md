# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial project skeleton: Cargo manifest, module layout, CLI flag parsing.
- FFmpeg-backed `VideoDecoder` streaming RGB24 frames.
- ASCII renderer with configurable luminance ramp (`--charset`).
- Aspect-ratio-preserving fit to terminal cells (1×2 pixel-per-char model).
- End-to-end first-frame rendering: `tuideo <video>` prints the opening frame.
- Full video playback loop with native framerate timing (ratatui + crossterm raw mode).
- `q` / `Esc` / `Ctrl-C` quit, live terminal resize.
- Braille rendering mode (2×4 dot cells, U+2800..U+28FF).
- Half-block rendering mode (`' '`, `▀`, `▄`, `█`).
- Mode dispatch via `--mode {ascii|braille|block}`.
- ANSI color rendering: truecolor (24-bit) with xterm-256 fallback, auto-detected
  via `COLORTERM`. Enabled with `--color`; toggle live with `c`.
- Block color mode emits `▀` with separate top/bottom RGB; ASCII and braille
  color modes apply the cell's average RGB as foreground.

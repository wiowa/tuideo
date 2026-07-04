# tuideo

> Watch videos as ASCII art in your terminal.

[![Crates.io](https://img.shields.io/crates/v/tuideo.svg)](https://crates.io/crates/tuideo)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

<p align="center">
  <img src="tuideo.gif" alt="tuideo playing a video in the terminal" width="700">
</p>

`tuideo` is a fast terminal video player written in Rust. It decodes any format
FFmpeg can read and paints frames into your terminal using ASCII, Unicode
braille, or half-block glyphs — with optional 24-bit color and synchronized
audio.

## Features

- **Three rendering modes** — ASCII luminance ramp, high-density Unicode braille
  (2×4 dots per cell), and Unicode half-block (2 pixels per cell).
- **True color** — 24-bit ANSI with automatic fallback to xterm-256, detected
  from `COLORTERM`.
- **Any format FFmpeg supports** — MP4, MKV, MOV, WebM, AVI, and more.
- **Synchronized audio** via `rodio`.
- **Native framerate** with live terminal resize handling.
- **Zero-config** — auto-detects terminal size, video framerate, and color depth.

## Install

### From source

```sh
cargo install --path .
```

### Requirements

- **Rust 1.75+**
- **FFmpeg** development libraries (`libavcodec`, `libavformat`, `libavutil`,
  `libswscale`).

<details>
<summary>Install FFmpeg</summary>

| Platform      | Command                              |
| ------------- | ------------------------------------ |
| macOS         | `brew install ffmpeg pkg-config`     |
| Debian/Ubuntu | `sudo apt install ffmpeg libavcodec-dev libavformat-dev libavutil-dev libswscale-dev pkg-config` |
| Arch          | `sudo pacman -S ffmpeg pkg-config`   |
| Fedora        | `sudo dnf install ffmpeg-devel pkg-config` |

</details>

## Usage

```sh
tuideo path/to/video.mp4
```

### Examples

```sh
# High-density braille rendering with true color
tuideo clip.mkv --mode braille --color

# Half-block mode, no audio, forced width
tuideo clip.mp4 --mode block --no-audio --width 120

# Custom ASCII ramp (darkest → brightest)
tuideo clip.mp4 --charset " .:-=+*#%@"
```

### Options

| Flag              | Description                                                   |
| ----------------- | ------------------------------------------------------------- |
| `-m, --mode`      | `ascii` (default), `braille`, or `block`                      |
| `-c, --color`     | Enable ANSI color                                             |
| `-w, --width`     | Force render width in columns                                 |
| `--fps`           | Override framerate                                            |
| `--charset`       | Custom ASCII luminance ramp                                   |
| `--no-audio`      | Disable audio playback                                        |

### Keybindings

| Key            | Action              |
| -------------- | ------------------- |
| `q`, `Esc`     | Quit                |
| `Ctrl-C`       | Quit                |
| `c`            | Toggle color        |

## Building

```sh
git clone https://github.com/wiowa/tuideo
cd tuideo
cargo build --release
./target/release/tuideo path/to/video.mp4
```

## License

MIT © [wiowa](https://github.com/wiowa)

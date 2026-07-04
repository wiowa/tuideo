//! CLI configuration parsed from command-line arguments.

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

/// Rendering mode for the video frames.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum RenderMode {
    /// Classic ASCII art using a luminance ramp.
    Ascii,
    /// Unicode braille for higher resolution.
    Braille,
    /// Unicode half-block characters.
    Block,
}

/// Watch videos as ASCII art in your terminal.
#[derive(Debug, Parser)]
#[command(name = "tuideo", version, about, long_about = None)]
pub struct Config {
    /// Path to the video file to play.
    pub file: PathBuf,

    /// Rendering mode.
    #[arg(short, long, value_enum, default_value_t = RenderMode::Ascii)]
    pub mode: RenderMode,

    /// Enable ANSI colors (truecolor when supported, fallback 256).
    #[arg(short, long)]
    pub color: bool,

    /// Disable audio playback.
    #[arg(long)]
    pub no_audio: bool,

    /// Force a rendering width in columns (default: auto-detect terminal).
    #[arg(short, long)]
    pub width: Option<u16>,

    /// Force a framerate (default: native framerate of the video).
    #[arg(long)]
    pub fps: Option<f32>,

    /// Custom ASCII luminance ramp (darkest to brightest).
    #[arg(long)]
    pub charset: Option<String>,
}

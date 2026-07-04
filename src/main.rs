//! tuideo — watch videos as ASCII art in your terminal.

mod audio;
mod config;
mod player;
mod render;
mod video;

use clap::Parser;
use color_eyre::eyre::Result;

use crate::config::Config;

fn main() -> Result<()> {
    color_eyre::install()?;
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .init();

    let config = Config::parse();
    tracing::debug!(?config, "parsed configuration");

    player::engine::run(config)
}

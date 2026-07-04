//! Main playback loop: decode in a worker thread, render via ratatui,
//! synchronize against `Instant`-based wall clock.

use std::io::{self, Stdout};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use color_eyre::eyre::{Report, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::config::{Config, RenderMode};
use crate::render::ascii::RAMP_SHORT;
use crate::render::color::truecolor_supported;
use crate::render::{ascii, block, braille};
use crate::video::decoder::VideoDecoder;
use crate::video::frame::Frame;

const FRAME_CHANNEL_DEPTH: usize = 5;
const EVENT_POLL: Duration = Duration::from_millis(1);
const LATE_DROP_MS: u64 = 100;

/// RAII guard that enables raw mode + alternate screen on enter and restores
/// the terminal on drop, even if a panic unwinds through us.
struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, crossterm::cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
        let _ = disable_raw_mode();
    }
}

/// Runs the playback loop until EOF, a user quit, or an error.
pub fn run(config: Config) -> Result<()> {
    let mut decoder = VideoDecoder::open(&config.file)?;

    let (tx, rx) = mpsc::sync_channel::<Result<Frame, Report>>(FRAME_CHANNEL_DEPTH);
    thread::Builder::new()
        .name("tuideo-decoder".into())
        .spawn(move || decode_loop(&mut decoder, &tx))?;

    let _guard = TerminalGuard::enter()?;
    let mut terminal: Terminal<CrosstermBackend<Stdout>> =
        Terminal::new(CrosstermBackend::new(io::stdout()))?;

    let ramp: Vec<char> = config
        .charset
        .as_deref()
        .unwrap_or(RAMP_SHORT)
        .chars()
        .collect();

    let truecolor = truecolor_supported();
    let mut color_enabled = config.color;
    let start = Instant::now();

    while let Ok(frame_result) = rx.recv() {
        let frame = frame_result?;

        if drain_events(&mut color_enabled)? {
            return Ok(());
        }

        let target = start + Duration::from_millis(frame.pts_ms.max(0) as u64);
        let now = Instant::now();
        if now < target {
            thread::sleep(target - now);
        } else if (now - target).as_millis() as u64 > LATE_DROP_MS {
            continue;
        }

        terminal.draw(|f| {
            let area = f.area();
            let buf = f.buffer_mut();
            match config.mode {
                RenderMode::Ascii => {
                    ascii::render_into_buffer(buf, area, &frame, &ramp, color_enabled, truecolor);
                }
                RenderMode::Braille => {
                    braille::render_into_buffer(
                        buf,
                        area,
                        &frame,
                        braille::DEFAULT_THRESHOLD,
                        color_enabled,
                        truecolor,
                    );
                }
                RenderMode::Block => {
                    block::render_into_buffer(
                        buf,
                        area,
                        &frame,
                        block::DEFAULT_THRESHOLD,
                        color_enabled,
                        truecolor,
                    );
                }
            }
        })?;
    }

    Ok(())
}

/// Decoder worker: pulls frames from FFmpeg and pushes them to the renderer.
/// Exits on EOF, on a decode error (after forwarding it), or when the
/// receiver is dropped (renderer quit).
fn decode_loop(decoder: &mut VideoDecoder, tx: &mpsc::SyncSender<Result<Frame, Report>>) {
    loop {
        match decoder.next_frame() {
            Ok(Some(frame)) => {
                if tx.send(Ok(frame)).is_err() {
                    break;
                }
            }
            Ok(None) => break,
            Err(e) => {
                let _ = tx.send(Err(e));
                break;
            }
        }
    }
}

/// Drains any pending terminal events, returning true if the user asked to quit.
/// Side effects on the live state (`color_enabled`) are applied in-place.
/// Resize events are absorbed silently — ratatui re-measures `frame.area()` on
/// each `draw`, so no extra bookkeeping is needed here.
fn drain_events(color_enabled: &mut bool) -> Result<bool> {
    while event::poll(EVENT_POLL)? {
        if let Event::Key(KeyEvent {
            code, modifiers, ..
        }) = event::read()?
        {
            match code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
                KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(true);
                }
                KeyCode::Char('c') => *color_enabled = !*color_enabled,
                _ => {}
            }
        }
    }
    Ok(false)
}

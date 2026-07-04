//! Audio playback via rodio, acting as the master clock for video.
//!
//! Architecture:
//! - A worker thread re-opens the input file and decodes the audio stream into
//!   f32-packed stereo via FFmpeg's resampler, pushing sample chunks to an
//!   mpsc channel.
//! - [`ChunkSource`] implements [`rodio::Source`] by pulling chunks from that
//!   channel and yielding individual samples to rodio's mixer thread.
//! - Every sample yielded increments a shared atomic, exposed as [`AudioClock`]
//!   so the playback engine can read the current audio position.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use color_eyre::eyre::{Result, eyre};
use ffmpeg_next as ffmpeg;
use ffmpeg::ChannelLayout;
use ffmpeg::format::{Sample, sample::Type as SampleType};
use ffmpeg::media::Type as MediaType;
use ffmpeg::util::frame::audio::Audio;
use rodio::source::Source;
use rodio::{ChannelCount, OutputStream, OutputStreamBuilder, Sample as RSample, SampleRate, Sink};

const CHUNK_CHANNEL_DEPTH: usize = 32;
const OUTPUT_CHANNELS: u16 = 2;

/// Live position of the audio playback, derived from the number of samples
/// already consumed by rodio's mixer.
#[derive(Clone)]
pub struct AudioClock {
    samples_played: Arc<AtomicU64>,
    sample_rate: u32,
    channels: u16,
}

impl AudioClock {
    /// Returns the elapsed playback duration.
    pub fn position(&self) -> Duration {
        let samples = self.samples_played.load(Ordering::Relaxed);
        let frames = samples / u64::from(self.channels);
        Duration::from_secs_f64(frames as f64 / f64::from(self.sample_rate))
    }
}

/// Owns the rodio output stream and sink for the playback session. Drop this
/// when playback ends — rodio stops playing once the stream is dropped.
pub struct AudioPlayer {
    _stream: OutputStream,
    sink: Sink,
    clock: AudioClock,
}

impl AudioPlayer {
    /// Opens the file's audio stream, sets up a paused rodio sink, and spawns
    /// the audio decoder worker. Call [`start`](Self::start) once video is
    /// ready to render the first frame.
    pub fn open(path: &Path) -> Result<Self> {
        ffmpeg::init()?;

        // Pre-flight: confirm the file has a usable audio stream and grab its
        // sample rate. We re-open the file in the worker; opening twice is
        // cheaper than synchronizing the FFmpeg context across threads.
        let probe = ffmpeg::format::input(path)?;
        let audio_stream = probe
            .streams()
            .best(MediaType::Audio)
            .ok_or_else(|| eyre!("no audio stream in {}", path.display()))?;
        let probe_codec = ffmpeg::codec::context::Context::from_parameters(audio_stream.parameters())?;
        let probe_decoder = probe_codec.decoder().audio()?;
        let sample_rate = probe_decoder.rate();
        drop(probe);

        let stream = OutputStreamBuilder::open_default_stream()
            .map_err(|e| eyre!("could not open default audio output: {e}"))?;
        let sink = Sink::connect_new(stream.mixer());
        sink.pause();

        let samples_played = Arc::new(AtomicU64::new(0));
        let clock = AudioClock {
            samples_played: samples_played.clone(),
            sample_rate,
            channels: OUTPUT_CHANNELS,
        };

        let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(CHUNK_CHANNEL_DEPTH);
        let path_owned: PathBuf = path.to_path_buf();
        thread::Builder::new()
            .name("tuideo-audio-decoder".into())
            .spawn(move || {
                if let Err(e) = decode_loop(&path_owned, &tx) {
                    tracing::warn!(error = %e, "audio decoder failed");
                }
            })?;

        let source = ChunkSource {
            rx,
            current: VecDeque::new(),
            sample_rate,
            channels: OUTPUT_CHANNELS,
            samples_played,
            eof: false,
        };
        sink.append(source);

        Ok(Self {
            _stream: stream,
            sink,
            clock,
        })
    }

    /// Returns a cheap-to-clone handle to the live playback clock.
    pub fn clock(&self) -> AudioClock {
        self.clock.clone()
    }

    /// Unpauses the sink. Call this exactly once, right before rendering the
    /// first video frame, so the audio clock and video share a t=0.
    pub fn start(&self) {
        self.sink.play();
    }
}

/// Rodio source backed by a chunked mpsc channel of f32 samples.
struct ChunkSource {
    rx: mpsc::Receiver<Vec<f32>>,
    current: VecDeque<f32>,
    sample_rate: u32,
    channels: u16,
    samples_played: Arc<AtomicU64>,
    eof: bool,
}

impl Iterator for ChunkSource {
    type Item = RSample;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(s) = self.current.pop_front() {
                self.samples_played.fetch_add(1, Ordering::Relaxed);
                return Some(s);
            }
            if self.eof {
                return None;
            }
            match self.rx.recv() {
                Ok(chunk) => self.current.extend(chunk),
                Err(_) => {
                    self.eof = true;
                    return None;
                }
            }
        }
    }
}

impl Source for ChunkSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.channels
    }
    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Decodes the file's audio stream into f32-packed stereo at the source's
/// native sample rate and forwards chunks to `tx` until EOF or the receiver
/// hangs up.
fn decode_loop(path: &Path, tx: &mpsc::SyncSender<Vec<f32>>) -> Result<()> {
    let mut ictx = ffmpeg::format::input(path)?;
    let stream = ictx
        .streams()
        .best(MediaType::Audio)
        .ok_or_else(|| eyre!("no audio stream in {}", path.display()))?;
    let stream_idx = stream.index();
    let params = stream.parameters();
    drop(stream);

    let codec_ctx = ffmpeg::codec::context::Context::from_parameters(params)?;
    let mut decoder = codec_ctx.decoder().audio()?;
    let src_rate = decoder.rate();

    let mut resampler = decoder.resampler(
        Sample::F32(SampleType::Packed),
        ChannelLayout::STEREO,
        src_rate,
    )?;

    let mut decoded = Audio::empty();
    let mut resampled = Audio::empty();
    let mut eof_sent = false;

    loop {
        if decoder.receive_frame(&mut decoded).is_ok() {
            resampler.run(&decoded, &mut resampled)?;
            if !push_samples(&resampled, tx) {
                return Ok(());
            }
            continue;
        }

        if eof_sent {
            return Ok(());
        }

        let mut packet = ffmpeg::Packet::empty();
        match packet.read(&mut ictx) {
            Ok(()) => {
                if packet.stream() == stream_idx {
                    decoder.send_packet(&packet)?;
                }
            }
            Err(ffmpeg::Error::Eof) => {
                decoder.send_eof()?;
                eof_sent = true;
            }
            Err(e) => return Err(e.into()),
        }
    }
}

/// Reads f32 packed samples out of a resampled audio frame and forwards them
/// as a single chunk. Returns `false` if the renderer hung up.
fn push_samples(frame: &Audio, tx: &mpsc::SyncSender<Vec<f32>>) -> bool {
    let plane = frame.data(0);
    let total = plane.len() / 4;
    let mut chunk = Vec::with_capacity(total);
    for bytes in plane.chunks_exact(4) {
        chunk.push(f32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    }
    tx.send(chunk).is_ok()
}

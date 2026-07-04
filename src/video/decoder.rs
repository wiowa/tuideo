//! FFmpeg-based video decoder yielding RGB24 frames.

use std::path::Path;

use color_eyre::eyre::{eyre, Result};
use ffmpeg::format::Pixel;
use ffmpeg::media::Type;
use ffmpeg::software::scaling::{context::Context as Scaler, flag::Flags};
use ffmpeg::util::frame::video::Video;
use ffmpeg_next as ffmpeg;

use crate::video::frame::Frame;

/// Streaming video decoder. Build with [`open`], then pull frames with
/// [`next_frame`]. Returns `Ok(None)` once the stream is fully drained.
///
/// SAFETY: ffmpeg-next's context types are not `Send` by default because they
/// wrap raw pointers, but the underlying FFmpeg objects are safe to move across
/// threads as long as only one thread ever owns and accesses them — which is
/// the invariant of our playback engine (decoder lives entirely on the worker
/// thread once spawned).
pub struct VideoDecoder {
    ictx: ffmpeg::format::context::Input,
    decoder: ffmpeg::decoder::Video,
    scaler: Scaler,
    stream_idx: usize,
    time_base_secs: f64,
    // Surfaced via accessors for the playback engine (phase 3+).
    #[allow(dead_code)]
    width: u32,
    #[allow(dead_code)]
    height: u32,
    eof_sent: bool,
}

// SAFETY: see struct-level doc comment.
unsafe impl Send for VideoDecoder {}

impl VideoDecoder {
    /// Opens a video file and prepares the decoder + RGB24 scaler.
    pub fn open(path: &Path) -> Result<Self> {
        ffmpeg::init()?;
        let ictx = ffmpeg::format::input(path)?;

        let stream = ictx
            .streams()
            .best(Type::Video)
            .ok_or_else(|| eyre!("no video stream found in {}", path.display()))?;
        let stream_idx = stream.index();
        let tb = stream.time_base();
        let time_base_secs = f64::from(tb.numerator()) / f64::from(tb.denominator());

        let codec_ctx = ffmpeg::codec::context::Context::from_parameters(stream.parameters())?;
        let decoder = codec_ctx.decoder().video()?;
        let width = decoder.width();
        let height = decoder.height();

        let scaler = Scaler::get(
            decoder.format(),
            width,
            height,
            Pixel::RGB24,
            width,
            height,
            Flags::BILINEAR,
        )?;

        Ok(Self {
            ictx,
            decoder,
            scaler,
            stream_idx,
            time_base_secs,
            width,
            height,
            eof_sent: false,
        })
    }

    /// Source frame width in pixels.
    #[allow(dead_code)]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Source frame height in pixels.
    #[allow(dead_code)]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Pulls the next decoded frame in RGB24, or `Ok(None)` at end of stream.
    pub fn next_frame(&mut self) -> Result<Option<Frame>> {
        let mut decoded = Video::empty();
        let mut rgb = Video::empty();

        loop {
            if self.decoder.receive_frame(&mut decoded).is_ok() {
                self.scaler.run(&decoded, &mut rgb)?;
                let pts = decoded.pts().unwrap_or(0);
                let pts_ms = (pts as f64 * self.time_base_secs * 1000.0) as i64;
                return Ok(Some(frame_from_video(&rgb, pts_ms)));
            }

            if self.eof_sent {
                return Ok(None);
            }

            let mut packet = ffmpeg::Packet::empty();
            match packet.read(&mut self.ictx) {
                Ok(()) => {
                    if packet.stream() == self.stream_idx {
                        self.decoder.send_packet(&packet)?;
                    }
                }
                Err(ffmpeg::Error::Eof) => {
                    self.decoder.send_eof()?;
                    self.eof_sent = true;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }
}

/// Copies an RGB24 ffmpeg frame into a tightly-packed [`Frame`], stripping any
/// stride padding that ffmpeg may have added for alignment.
fn frame_from_video(video: &Video, pts_ms: i64) -> Frame {
    let w = video.width() as usize;
    let h = video.height() as usize;
    let stride = video.stride(0);
    let src = video.data(0);

    let row_bytes = w * 3;
    let mut data = Vec::with_capacity(row_bytes * h);
    for y in 0..h {
        let start = y * stride;
        data.extend_from_slice(&src[start..start + row_bytes]);
    }

    Frame {
        data,
        width: w as u32,
        height: h as u32,
        pts_ms,
    }
}

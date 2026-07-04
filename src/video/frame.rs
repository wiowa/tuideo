//! Decoded video frame in packed RGB8.

/// A single video frame.
#[derive(Debug, Clone)]
pub struct Frame {
    /// Packed RGB pixels (row-major, 3 bytes per pixel, no stride padding).
    pub data: Vec<u8>,
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Presentation timestamp in milliseconds from the start of the stream.
    // Consumed by the playback engine in phase 3.
    #[allow(dead_code)]
    pub pts_ms: i64,
}

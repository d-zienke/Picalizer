//! WebP encoder

use super::{EncodeOptions, ImageEncoder};
use crate::decode::DecodedImage;
use crate::error::Result;

/// WebP image encoder
pub struct WebpEncoder {
    /// Use lossless compression
    pub lossless: bool,
}

impl WebpEncoder {
    /// Create a new WebP encoder (lossy by default)
    pub fn new() -> Self {
        Self { lossless: false }
    }

    /// Create a lossless WebP encoder
    pub fn lossless() -> Self {
        Self { lossless: true }
    }
}

impl Default for WebpEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageEncoder for WebpEncoder {
    fn encode(&self, image: &DecodedImage, options: &EncodeOptions) -> Result<Vec<u8>> {
        log::info!(
            "Encoding WebP: {}x{}, quality: {}, lossless: {}",
            image.width,
            image.height,
            options.quality,
            self.lossless
        );

        let encoder = webp::Encoder::from_rgb(
            &image.data,
            image.width,
            image.height,
        );

        let webp_data = if self.lossless {
            encoder.encode_lossless()
        } else {
            encoder.encode(options.quality as f32)
        };

        log::info!(
            "WebP encoding complete: {} bytes (compression ratio: {:.2}x)",
            webp_data.len(),
            image.data.len() as f64 / webp_data.len() as f64
        );

        Ok(webp_data.to_vec())
    }

    fn name(&self) -> &'static str {
        if self.lossless {
            "WebP (lossless)"
        } else {
            "WebP (lossy)"
        }
    }

    fn extension(&self) -> &'static str {
        "webp"
    }
}

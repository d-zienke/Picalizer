//! Image encoding module
//!
//! This module provides encoders for various image formats.

pub mod jpeg;
pub mod png;
pub mod webp;

use crate::decode::DecodedImage;
use crate::error::Result;

/// Options for image encoding
#[derive(Debug, Clone)]
pub struct EncodeOptions {
    /// Quality setting (1-100, higher is better)
    pub quality: u8,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self { quality: 90 }
    }
}

impl EncodeOptions {
    /// Create new encode options with specified quality
    pub fn new(quality: u8) -> Self {
        Self {
            quality: quality.clamp(1, 100),
        }
    }
}

/// Trait for image encoders
pub trait ImageEncoder {
    /// Encode an image to bytes
    fn encode(&self, image: &DecodedImage, options: &EncodeOptions) -> Result<Vec<u8>>;

    /// Get the encoder name
    fn name(&self) -> &'static str;

    /// Get the file extension for this format
    fn extension(&self) -> &'static str;
}

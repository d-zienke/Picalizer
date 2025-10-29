//! Image decoding module
//!
//! This module provides decoders for various image formats.

pub mod heif;
pub mod standard;

use crate::error::Result;

/// Represents a decoded image with raw pixel data
#[derive(Debug)]
pub struct DecodedImage {
    /// Raw RGB or RGBA pixel data
    pub data: Vec<u8>,
    /// Image width in pixels
    pub width: u32,
    /// Image height in pixels
    pub height: u32,
    /// Number of color channels (3 for RGB, 4 for RGBA)
    pub channels: u8,
    /// Bits per pixel component (usually 8)
    pub bit_depth: u8,
    /// ICC color profile data (if present)
    pub icc_profile: Option<Vec<u8>>,
}

impl DecodedImage {
    /// Create a new decoded image
    pub fn new(data: Vec<u8>, width: u32, height: u32, channels: u8) -> Self {
        Self {
            data,
            width,
            height,
            channels,
            bit_depth: 8,
            icc_profile: None,
        }
    }

    /// Get the total number of pixels
    pub fn pixel_count(&self) -> usize {
        (self.width * self.height) as usize
    }

    /// Get the expected data size in bytes
    pub fn expected_size(&self) -> usize {
        self.pixel_count() * self.channels as usize
    }

    /// Check if the image has an alpha channel
    pub fn has_alpha(&self) -> bool {
        self.channels == 4
    }
}

/// Trait for image decoders
pub trait ImageDecoder {
    /// Decode image data from bytes
    fn decode(&self, data: &[u8]) -> Result<DecodedImage>;

    /// Check if this decoder supports the given data (magic bytes check)
    fn supports(&self, data: &[u8]) -> bool;

    /// Get the decoder name
    fn name(&self) -> &'static str;
}

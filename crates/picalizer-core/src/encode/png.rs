//! PNG encoder

use super::{EncodeOptions, ImageEncoder};
use crate::decode::DecodedImage;
use crate::error::{PicalizerError, Result};
use image::{ImageBuffer, RgbImage, RgbaImage};
use std::io::Cursor;

/// PNG image encoder
pub struct PngEncoder {
    /// Compression level (0-9, higher = smaller but slower)
    pub compression_level: u8,
}

impl PngEncoder {
    /// Create a new PNG encoder with default compression
    pub fn new() -> Self {
        Self {
            compression_level: 6, // Default balanced compression
        }
    }

    /// Create a PNG encoder with custom compression level
    pub fn with_compression(level: u8) -> Self {
        Self {
            compression_level: level.min(9),
        }
    }
}

impl Default for PngEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageEncoder for PngEncoder {
    fn encode(&self, image: &DecodedImage, _options: &EncodeOptions) -> Result<Vec<u8>> {
        log::info!(
            "Encoding PNG: {}x{}, channels: {}, compression: {}",
            image.width,
            image.height,
            image.channels,
            self.compression_level
        );

        let mut output = Cursor::new(Vec::new());

        if image.has_alpha() {
            // RGBA
            let img_buffer = ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                image.width,
                image.height,
                image.data.clone(),
            )
            .ok_or_else(|| PicalizerError::PngEncodeError("Invalid RGBA image buffer".to_string()))?;

            let rgba_image = RgbaImage::from(img_buffer);
            
            rgba_image
                .write_to(&mut output, image::ImageFormat::Png)
                .map_err(|e| PicalizerError::PngEncodeError(format!("Failed to encode PNG: {}", e)))?;
        } else {
            // RGB
            let img_buffer = ImageBuffer::<image::Rgb<u8>, _>::from_raw(
                image.width,
                image.height,
                image.data.clone(),
            )
            .ok_or_else(|| PicalizerError::PngEncodeError("Invalid RGB image buffer".to_string()))?;

            let rgb_image = RgbImage::from(img_buffer);
            
            rgb_image
                .write_to(&mut output, image::ImageFormat::Png)
                .map_err(|e| PicalizerError::PngEncodeError(format!("Failed to encode PNG: {}", e)))?;
        }

        let png_data = output.into_inner();

        log::info!("PNG encoding complete: {} bytes", png_data.len());

        Ok(png_data)
    }

    fn name(&self) -> &'static str {
        "PNG"
    }

    fn extension(&self) -> &'static str {
        "png"
    }
}

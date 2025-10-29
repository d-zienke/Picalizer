//! Standard image format decoders (JPEG, PNG, WebP, etc.)
//! 
//! Uses the `image` crate for common formats.

use super::{DecodedImage, ImageDecoder};
use crate::error::{PicalizerError, Result};
use image::{DynamicImage, GenericImageView};

/// Universal decoder for standard image formats (JPEG, PNG, WebP, BMP, etc.)
pub struct StandardDecoder;

impl StandardDecoder {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StandardDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageDecoder for StandardDecoder {
    fn decode(&self, data: &[u8]) -> Result<DecodedImage> {
        // Use image crate to decode
        let img = image::load_from_memory(data)
            .map_err(|e| PicalizerError::ImageDecodeError(format!("Failed to decode image: {}", e)))?;

        let (width, height) = img.dimensions();
        
        log::info!(
            "Decoding standard format: {}x{}, color: {:?}",
            width,
            height,
            img.color()
        );

        // Convert to RGB or RGBA
        let (pixel_data, channels) = match img {
            DynamicImage::ImageRgb8(rgb) => {
                (rgb.into_raw(), 3)
            }
            DynamicImage::ImageRgba8(rgba) => {
                (rgba.into_raw(), 4)
            }
            // Convert other formats to RGB8
            _ => {
                log::debug!("Converting {:?} to RGB8", img.color());
                let rgb = img.to_rgb8();
                (rgb.into_raw(), 3)
            }
        };

        log::info!(
            "Successfully decoded image: {} bytes, {} channels",
            pixel_data.len(),
            channels
        );

        Ok(DecodedImage::new(pixel_data, width, height, channels))
    }

    fn supports(&self, data: &[u8]) -> bool {
        // Try to guess format from magic bytes
        image::guess_format(data).is_ok()
    }

    fn name(&self) -> &'static str {
        "Standard formats (JPEG/PNG/WebP/BMP/etc.)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jpeg_magic_bytes() {
        let decoder = StandardDecoder::new();
        
        // JPEG magic bytes: FF D8 FF
        let jpeg_data = b"\xFF\xD8\xFF\xE0\x00\x10JFIF";
        assert!(decoder.supports(jpeg_data));
    }

    #[test]
    fn test_png_magic_bytes() {
        let decoder = StandardDecoder::new();
        
        // PNG magic bytes
        let png_data = b"\x89PNG\r\n\x1a\n";
        assert!(decoder.supports(png_data));
    }
}

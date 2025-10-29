//! HEIF/HEIC decoder using libheif

use super::{DecodedImage, ImageDecoder};
use crate::error::{PicalizerError, Result};
use libheif_rs::{ColorSpace, HeifContext, LibHeif, RgbChroma};

/// HEIF/HEIC image decoder
pub struct HeifDecoder {
    lib: LibHeif,
}

impl HeifDecoder {
    /// Create a new HEIF decoder
    pub fn new() -> Self {
        Self {
            lib: LibHeif::new(),
        }
    }
}

impl Default for HeifDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageDecoder for HeifDecoder {
    fn decode(&self, data: &[u8]) -> Result<DecodedImage> {
        // Create HEIF context from bytes
        let ctx = HeifContext::read_from_bytes(data)
            .map_err(|e| PicalizerError::HeifDecodeError(format!("Failed to read HEIF: {}", e)))?;

        // Get primary image handle
        let handle = ctx
            .primary_image_handle()
            .map_err(|e| PicalizerError::HeifDecodeError(format!("Failed to get image handle: {}", e)))?;

        // Get image dimensions
        let width = handle.width();
        let height = handle.height();
        let has_alpha = handle.has_alpha_channel();

        log::info!(
            "Decoding HEIF image: {}x{}, alpha: {}, bit depth: {}",
            width,
            height,
            has_alpha,
            handle.luma_bits_per_pixel()
        );

        // Extract ICC profile if present
        let icc_profile = handle.color_profile_raw().map(|profile| profile.data.to_vec());

        if icc_profile.is_some() {
            log::debug!("ICC profile found in HEIF image");
        }

        // Decode to RGB or RGBA
        let color_space = if has_alpha {
            ColorSpace::Rgb(RgbChroma::Rgba)
        } else {
            ColorSpace::Rgb(RgbChroma::Rgb)
        };

        let decoded = self
            .lib
            .decode(&handle, color_space, None)
            .map_err(|e| PicalizerError::HeifDecodeError(format!("Failed to decode image: {}", e)))?;

        // Extract pixel data from interleaved plane
        let planes = decoded.planes();
        let plane = planes
            .interleaved
            .as_ref()
            .ok_or_else(|| PicalizerError::HeifDecodeError("No interleaved plane found".to_string()))?;

        // Copy pixel data
        // Note: We need to handle stride (row padding)
        let channels = if has_alpha { 4 } else { 3 };
        let row_size = width as usize * channels as usize;
        let mut pixel_data = Vec::with_capacity(row_size * height as usize);

        for y in 0..height as usize {
            let row_start = y * plane.stride;
            let row_end = row_start + row_size;
            pixel_data.extend_from_slice(&plane.data[row_start..row_end]);
        }

        log::info!("Successfully decoded HEIF image: {} bytes", pixel_data.len());

        let mut image = DecodedImage::new(pixel_data, width, height, channels);
        image.icc_profile = icc_profile;

        Ok(image)
    }

    fn supports(&self, data: &[u8]) -> bool {
        // HEIF files have "ftyp" at offset 4
        if data.len() < 12 {
            return false;
        }

        let ftyp = &data[4..8];
        if ftyp != b"ftyp" {
            return false;
        }

        // Check for HEIC/HEIF brand
        let brand = &data[8..12];
        matches!(
            brand,
            b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"hevm" | b"hevs" | b"mif1"
        )
    }

    fn name(&self) -> &'static str {
        "HEIF/HEIC"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_bytes() {
        let decoder = HeifDecoder::new();

        // Valid HEIC magic bytes
        let heic_data = b"\x00\x00\x00\x18ftypheic\x00\x00\x00\x00";
        assert!(decoder.supports(heic_data));

        // Invalid data
        let invalid_data = b"not a heic file";
        assert!(!decoder.supports(invalid_data));
    }
}

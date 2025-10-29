//! JPEG encoder using mozjpeg

use super::{EncodeOptions, ImageEncoder};
use crate::decode::DecodedImage;
use crate::error::{PicalizerError, Result};

/// JPEG image encoder using mozjpeg
pub struct JpegEncoder {
    /// Use 4:4:4 chroma subsampling (better quality, larger files)
    pub use_444_subsampling: bool,
}

impl JpegEncoder {
    /// Create a new JPEG encoder with default settings
    pub fn new() -> Self {
        Self {
            use_444_subsampling: false,
        }
    }

    /// Create a JPEG encoder with 4:4:4 subsampling (no chroma subsampling)
    pub fn with_444_subsampling() -> Self {
        Self {
            use_444_subsampling: true,
        }
    }
}

impl Default for JpegEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageEncoder for JpegEncoder {
    fn encode(&self, image: &DecodedImage, options: &EncodeOptions) -> Result<Vec<u8>> {
        log::info!(
            "Encoding JPEG: {}x{}, quality: {}",
            image.width,
            image.height,
            options.quality
        );

        // Prepare pixel data (strip alpha if needed)
        let rgb_data = if image.has_alpha() {
            log::warn!("JPEG doesn't support alpha channel, it will be stripped");
            strip_alpha(&image.data, image.width, image.height)
        } else {
            image.data.clone()
        };

        // Create and configure compressor
        let mut comp = mozjpeg::Compress::new(mozjpeg::ColorSpace::JCS_RGB);
        comp.set_size(image.width as usize, image.height as usize);
        comp.set_quality(options.quality as f32);
        comp.set_optimize_coding(true);
        
        // Start compression (output to Vec<u8>)
        let mut comp = comp
            .start_compress(Vec::new())
            .map_err(|e| PicalizerError::JpegEncodeError(format!("Failed to start compression: {:?}", e)))?;
        
        // Write all scanlines at once
        comp.write_scanlines(&rgb_data)
            .map_err(|e| PicalizerError::JpegEncodeError(format!("Failed to write scanlines: {:?}", e)))?;
        
        // Finish compression and get the JPEG data
        let jpeg_data = comp
            .finish()
            .map_err(|e| PicalizerError::JpegEncodeError(format!("Failed to finish compression: {:?}", e)))?;

        log::info!(
            "JPEG encoding complete: {} bytes (compression ratio: {:.2}x)",
            jpeg_data.len(),
            rgb_data.len() as f64 / jpeg_data.len() as f64
        );

        Ok(jpeg_data)
    }

    fn name(&self) -> &'static str {
        "JPEG (mozjpeg)"
    }

    fn extension(&self) -> &'static str {
        "jpg"
    }
}

/// Strip alpha channel from RGBA data
fn strip_alpha(rgba_data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let pixel_count = (width * height) as usize;
    let mut rgb_data = Vec::with_capacity(pixel_count * 3);

    for i in 0..pixel_count {
        let offset = i * 4;
        rgb_data.push(rgba_data[offset]);     // R
        rgb_data.push(rgba_data[offset + 1]); // G
        rgb_data.push(rgba_data[offset + 2]); // B
        // Skip alpha (offset + 3)
    }

    rgb_data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_alpha() {
        // RGBA: Red pixel with 50% alpha
        let rgba = vec![255, 0, 0, 128];
        let rgb = strip_alpha(&rgba, 1, 1);
        
        assert_eq!(rgb.len(), 3);
        assert_eq!(rgb, vec![255, 0, 0]);
    }

    #[test]
    fn test_encode_options() {
        let opts = EncodeOptions::new(95);
        assert_eq!(opts.quality, 95);

        // Test clamping
        let opts_high = EncodeOptions::new(150);
        assert_eq!(opts_high.quality, 100);

        let opts_low = EncodeOptions::new(0);
        assert_eq!(opts_low.quality, 1);
    }
}

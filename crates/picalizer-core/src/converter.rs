//! Universal image converter
//!
//! Automatically detects input format and converts to desired output format.

use crate::decode::{heif::HeifDecoder, standard::StandardDecoder, DecodedImage, ImageDecoder};
use crate::encode::{jpeg::JpegEncoder, png::PngEncoder, webp::WebpEncoder, EncodeOptions, ImageEncoder};
use crate::error::{PicalizerError, Result};
use std::path::Path;

/// Supported output formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Jpeg,
    Png,
    WebP,
}

impl OutputFormat {
    /// Get file extension for this format
    pub fn extension(&self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "jpg",
            OutputFormat::Png => "png",
            OutputFormat::WebP => "webp",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "jpg" | "jpeg" => Some(OutputFormat::Jpeg),
            "png" => Some(OutputFormat::Png),
            "webp" => Some(OutputFormat::WebP),
            _ => None,
        }
    }

    /// Get all available formats
    pub fn all() -> Vec<Self> {
        vec![OutputFormat::Jpeg, OutputFormat::Png, OutputFormat::WebP]
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Jpeg => write!(f, "JPEG"),
            OutputFormat::Png => write!(f, "PNG"),
            OutputFormat::WebP => write!(f, "WebP"),
        }
    }
}

/// Universal image converter
pub struct Converter {
    heif_decoder: HeifDecoder,
    standard_decoder: StandardDecoder,
}

impl Converter {
    /// Create a new converter
    pub fn new() -> Self {
        Self {
            heif_decoder: HeifDecoder::new(),
            standard_decoder: StandardDecoder::new(),
        }
    }

    /// Detect and decode image from bytes
    pub fn decode(&self, data: &[u8]) -> Result<DecodedImage> {
        // Try HEIF first (more specific)
        if self.heif_decoder.supports(data) {
            log::info!("Detected HEIF/HEIC format");
            return self.heif_decoder.decode(data);
        }

        // Try standard formats
        if self.standard_decoder.supports(data) {
            log::info!("Detected standard image format");
            return self.standard_decoder.decode(data);
        }

        Err(PicalizerError::UnsupportedFormat {
            path: Path::new("unknown").to_path_buf(),
        })
    }

    /// Encode image to specified format
    pub fn encode(
        &self,
        image: &DecodedImage,
        format: OutputFormat,
        options: &EncodeOptions,
    ) -> Result<Vec<u8>> {
        match format {
            OutputFormat::Jpeg => {
                let encoder = JpegEncoder::new();
                encoder.encode(image, options)
            }
            OutputFormat::Png => {
                let encoder = PngEncoder::new();
                encoder.encode(image, options)
            }
            OutputFormat::WebP => {
                let encoder = WebpEncoder::new();
                encoder.encode(image, options)
            }
        }
    }

    /// Convert image from one format to another
    pub fn convert(
        &self,
        input_data: &[u8],
        output_format: OutputFormat,
        options: &EncodeOptions,
    ) -> Result<Vec<u8>> {
        // Decode
        let image = self.decode(input_data)?;

        // Encode
        self.encode(&image, output_format, options)
    }
}

impl Default for Converter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_from_str() {
        assert_eq!(OutputFormat::from_str("jpg"), Some(OutputFormat::Jpeg));
        assert_eq!(OutputFormat::from_str("JPEG"), Some(OutputFormat::Jpeg));
        assert_eq!(OutputFormat::from_str("png"), Some(OutputFormat::Png));
        assert_eq!(OutputFormat::from_str("webp"), Some(OutputFormat::WebP));
        assert_eq!(OutputFormat::from_str("unknown"), None);
    }

    #[test]
    fn test_output_format_extension() {
        assert_eq!(OutputFormat::Jpeg.extension(), "jpg");
        assert_eq!(OutputFormat::Png.extension(), "png");
        assert_eq!(OutputFormat::WebP.extension(), "webp");
    }
}

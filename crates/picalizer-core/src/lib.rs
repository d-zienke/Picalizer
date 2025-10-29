//! Picalizer Core Library
//!
//! This is the main library for image conversion operations.
//! It provides high-quality image decoding, processing, and encoding.

pub mod converter;
pub mod decode;
pub mod encode;
pub mod error;

// Re-export commonly used types
pub use error::{PicalizerError, Result};
pub use decode::{DecodedImage, ImageDecoder};
pub use encode::{EncodeOptions, ImageEncoder};
pub use converter::{Converter, OutputFormat};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}

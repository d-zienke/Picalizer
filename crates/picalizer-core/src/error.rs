//! Error types for Picalizer
//!
//! This module defines all error types that can occur during image processing.
//! Each error has a unique code for easy debugging.

use std::path::PathBuf;
use thiserror::Error;

/// Main error type for Picalizer operations
#[derive(Error, Debug)]
pub enum PicalizerError {
    // === Decoding errors ===
    #[error("E-DEC-HEIF-01: Failed to decode HEIC/HEIF file: {0}")]
    HeifDecodeError(String),

    #[error("E-DEC-IMG-01: Failed to decode image: {0}")]
    ImageDecodeError(String),

    #[error("E-DEC-FMT-01: Unsupported image format for file: {path}")]
    UnsupportedFormat { path: PathBuf },

    #[error("E-DEC-MAGIC-01: Invalid magic bytes, file may be corrupted: {path}")]
    InvalidMagicBytes { path: PathBuf },

    // === Encoding errors ===
    #[error("E-ENC-JPEG-01: Failed to encode JPEG: {0}")]
    JpegEncodeError(String),

    #[error("E-ENC-PNG-01: Failed to encode PNG: {0}")]
    PngEncodeError(String),

    #[error("E-ENC-WEBP-01: Failed to encode WebP: {0}")]
    WebpEncodeError(String),

    // === Color management errors ===
    #[error("E-COLOR-ICC-01: Failed to process ICC profile: {0}")]
    IccError(String),

    #[error("E-COLOR-CONV-01: Color conversion failed: {0}")]
    ColorConversionError(String),

    // === EXIF errors ===
    #[error("E-EXIF-READ-01: Failed to read EXIF data: {0}")]
    ExifReadError(String),

    #[error("E-EXIF-WRITE-01: Failed to write EXIF data: {0}")]
    ExifWriteError(String),

    // === Resize errors ===
    #[error("E-RESIZE-01: Image resize failed: {0}")]
    ResizeError(String),

    #[error("E-RESIZE-DIM-01: Invalid dimensions: {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },

    // === I/O errors ===
    #[error("E-IO-READ-01: Failed to read file {path}: {source}")]
    FileReadError {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("E-IO-WRITE-01: Failed to write file {path}: {source}")]
    FileWriteError {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("E-IO-NOTFOUND-01: File not found: {path}")]
    FileNotFound { path: PathBuf },

    // === Configuration errors ===
    #[error("E-CFG-PRESET-01: Invalid preset configuration: {0}")]
    InvalidPreset(String),

    #[error("E-CFG-QUALITY-01: Invalid quality value: {value} (must be 1-100)")]
    InvalidQuality { value: u8 },

    // === Generic errors ===
    #[error("E-UNKNOWN-01: Unexpected error: {0}")]
    Unknown(String),
}

/// Specialized Result type for Picalizer operations
pub type Result<T> = std::result::Result<T, PicalizerError>;

// Implement conversions from common error types
impl From<std::io::Error> for PicalizerError {
    fn from(err: std::io::Error) -> Self {
        PicalizerError::Unknown(err.to_string())
    }
}

impl From<image::ImageError> for PicalizerError {
    fn from(err: image::ImageError) -> Self {
        PicalizerError::ImageDecodeError(err.to_string())
    }
}

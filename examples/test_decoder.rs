//! Test the HEIF decoder implementation
//!
//! Run with: cargo run --example test_decoder

use picalizer_core::decode::heif::HeifDecoder;
use picalizer_core::decode::ImageDecoder;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    env_logger::init();

    println!("=== Testing Picalizer HEIF Decoder ===\n");

    let test_file = "test_file.heic";
    println!("📁 Loading: {}", test_file);

    let data = fs::read(test_file)?;
    println!("   File size: {} bytes", data.len());

    // Create decoder
    let decoder = HeifDecoder::new();
    println!("   Decoder: {}", decoder.name());

    // Check if supported
    if !decoder.supports(&data) {
        eprintln!("❌ File format not supported!");
        return Ok(());
    }
    println!("✅ Format supported");

    // Decode
    println!("\n🎨 Decoding image...");
    let image = decoder.decode(&data)?;

    println!("✅ Decode successful!\n");
    println!("📊 Image details:");
    println!("   Dimensions: {}x{} pixels", image.width, image.height);
    println!("   Channels: {} ({})", image.channels, if image.has_alpha() { "RGBA" } else { "RGB" });
    println!("   Bit depth: {} bits", image.bit_depth);
    println!("   Data size: {} bytes", image.data.len());
    println!("   Expected size: {} bytes", image.expected_size());
    println!("   Pixel count: {}", image.pixel_count());
    
    if let Some(icc) = &image.icc_profile {
        println!("   ICC Profile: {} bytes", icc.len());
    } else {
        println!("   ICC Profile: None");
    }

    // Verify data integrity
    assert_eq!(
        image.data.len(),
        image.expected_size(),
        "Data size mismatch!"
    );

    println!("\n✨ All checks passed!");

    Ok(())
}

//! Proof of Concept: HEIF/HEIC Decoding
//!
//! This example demonstrates basic HEIC file decoding using libheif-rs.
//! Run with: cargo run --example poc_heif_decode

use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Picalizer PoC: HEIF Decoding ===\n");

    // Path to test file
    let test_file = Path::new("test_file.heic");
    
    if !test_file.exists() {
        eprintln!("❌ Error: test_file.heic not found!");
        eprintln!("   Please add a HEIC file to the project root.");
        return Ok(());
    }

    println!("📁 Reading file: {}", test_file.display());
    let file_data = fs::read(test_file)?;
    println!("   File size: {} bytes", file_data.len());

    // Check magic bytes (HEIC files start with specific bytes)
    if file_data.len() >= 12 {
        let ftyp = &file_data[4..8];
        let brand = &file_data[8..12];
        println!("   File type: {:?}", String::from_utf8_lossy(ftyp));
        println!("   Brand: {:?}", String::from_utf8_lossy(brand));
    }

    println!("\n🔍 Attempting to decode with libheif...");
    
    // Create HEIF context
    let ctx = libheif_rs::HeifContext::read_from_bytes(&file_data)?;
    
    // Get primary image handle
    let handle = ctx.primary_image_handle()?;
    
    println!("✅ Successfully decoded HEIC file!");
    println!("\n📊 Image Information:");
    println!("   Width: {} px", handle.width());
    println!("   Height: {} px", handle.height());
    println!("   Has alpha channel: {}", handle.has_alpha_channel());
    println!("   Bit depth: {} bits", handle.luma_bits_per_pixel());
    
    // Check for ICC color profile
    match handle.color_profile_raw() {
        Some(icc_data) => {
            println!("   ICC Profile: Present ({} bytes)", icc_data.data.len());
        }
        None => {
            println!("   ICC Profile: None");
        }
    }

    // Decode to RGB
    println!("\n🎨 Decoding to RGB...");
    let image = libheif_rs::LibHeif::new();
    let decoded = image.decode(
        &handle,
        libheif_rs::ColorSpace::Rgb(libheif_rs::RgbChroma::Rgb),
        None,
    )?;
    
    println!("✅ Decoded successfully!");
    println!("   Color space: RGB");
    
    // Get image data from interleaved plane
    let planes = decoded.planes();
    if let Some(plane) = &planes.interleaved {
        println!("   Data size: {} bytes", plane.data.len());
        println!("   Stride: {} bytes", plane.stride);
        println!("   Width: {} px", plane.width);
        println!("   Height: {} px", plane.height);
    }

    println!("\n✨ PoC completed successfully!");
    println!("   Next step: Implement full decoder in picalizer-core");

    Ok(())
}

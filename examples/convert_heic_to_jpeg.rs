//! Full conversion example: HEIC → JPEG
//!
//! This demonstrates the complete workflow:
//! 1. Read HEIC file
//! 2. Decode to RGB
//! 3. Encode to JPEG
//! 4. Save to disk
//!
//! Run with: cargo run --example convert_heic_to_jpeg

use picalizer_core::decode::heif::HeifDecoder;
use picalizer_core::decode::ImageDecoder;
use picalizer_core::encode::jpeg::JpegEncoder;
use picalizer_core::encode::{EncodeOptions, ImageEncoder};
use std::fs;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    println!("=== Picalizer: HEIC → JPEG Conversion ===\n");

    let input_file = "test_file.heic";
    let output_file = "output.jpg";
    let quality = 92;

    // Read input file
    println!("📁 Reading: {}", input_file);
    let input_data = fs::read(input_file)?;
    println!("   Size: {} bytes ({:.2} MB)", input_data.len(), input_data.len() as f64 / 1_048_576.0);

    // Decode
    println!("\n🔍 Decoding HEIC...");
    let decoder = HeifDecoder::new();
    
    let decode_start = Instant::now();
    let image = decoder.decode(&input_data)?;
    let decode_time = decode_start.elapsed();
    
    println!("✅ Decoded in {:.2}s", decode_time.as_secs_f64());
    println!("   Dimensions: {}x{} px", image.width, image.height);
    println!("   Channels: {}", image.channels);
    println!("   Raw data: {} bytes ({:.2} MB)", 
        image.data.len(), 
        image.data.len() as f64 / 1_048_576.0
    );

    // Encode
    println!("\n🎨 Encoding to JPEG (quality: {})...", quality);
    let encoder = JpegEncoder::new();
    let options = EncodeOptions::new(quality);
    
    let encode_start = Instant::now();
    let jpeg_data = encoder.encode(&image, &options)?;
    let encode_time = encode_start.elapsed();
    
    println!("✅ Encoded in {:.2}s", encode_time.as_secs_f64());
    println!("   JPEG size: {} bytes ({:.2} MB)", 
        jpeg_data.len(), 
        jpeg_data.len() as f64 / 1_048_576.0
    );
    println!("   Compression ratio: {:.2}x", 
        image.data.len() as f64 / jpeg_data.len() as f64
    );

    // Save
    println!("\n💾 Saving: {}", output_file);
    fs::write(output_file, &jpeg_data)?;
    println!("✅ Saved successfully!");

    // Summary
    let total_time = decode_time + encode_time;
    println!("\n📊 Summary:");
    println!("   Input:  {} ({:.2} MB)", input_file, input_data.len() as f64 / 1_048_576.0);
    println!("   Output: {} ({:.2} MB)", output_file, jpeg_data.len() as f64 / 1_048_576.0);
    println!("   Size reduction: {:.1}%", 
        (1.0 - jpeg_data.len() as f64 / input_data.len() as f64) * 100.0
    );
    println!("   Total time: {:.2}s", total_time.as_secs_f64());
    println!("   Speed: {:.2} MP/s", 
        image.pixel_count() as f64 / 1_000_000.0 / total_time.as_secs_f64()
    );

    println!("\n✨ Conversion complete!");

    Ok(())
}

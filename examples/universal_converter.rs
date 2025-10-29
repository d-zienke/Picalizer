//! Universal converter example
//!
//! Demonstrates conversion between any supported formats
//!
//! Run with: cargo run --example universal_converter

use picalizer_core::{Converter, EncodeOptions, OutputFormat};
use std::fs;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    println!("=== Picalizer Universal Converter ===\n");

    let input_file = "test_file.heic";
    
    // Test all output formats
    let formats = vec![
        ("output.jpg", OutputFormat::Jpeg, 92),
        ("output.png", OutputFormat::Png, 100),
        ("output.webp", OutputFormat::WebP, 90),
    ];

    // Read input once
    println!("📁 Reading: {}", input_file);
    let input_data = fs::read(input_file)?;
    println!("   Size: {} bytes ({:.2} MB)\n", 
        input_data.len(), 
        input_data.len() as f64 / 1_048_576.0
    );

    let converter = Converter::new();

    for (output_file, format, quality) in formats {
        println!("🎨 Converting to {} (quality: {})...", format.extension().to_uppercase(), quality);
        
        let start = Instant::now();
        let options = EncodeOptions::new(quality);
        let output_data = converter.convert(&input_data, format, &options)?;
        let duration = start.elapsed();

        fs::write(output_file, &output_data)?;

        println!("✅ Saved: {}", output_file);
        println!("   Size: {} bytes ({:.2} MB)", 
            output_data.len(), 
            output_data.len() as f64 / 1_048_576.0
        );
        println!("   Time: {:.2}s", duration.as_secs_f64());
        println!("   Compression vs input: {:.1}%\n",
            (1.0 - output_data.len() as f64 / input_data.len() as f64) * 100.0
        );
    }

    println!("✨ All conversions complete!");

    Ok(())
}

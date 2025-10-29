//! Picalizer CLI - Command-line interface for image conversion

use clap::{Parser, Subcommand};
use picalizer_core::VERSION;

/// Picalizer - Pro-quality offline image converter
#[derive(Parser)]
#[command(name = "picalizer")]
#[command(version = VERSION)]
#[command(about = "Convert HEIC/HEIF images to JPG/PNG/WebP with quality control", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert images
    Convert {
        /// Input file or directory
        input: String,
        
        /// Output directory
        #[arg(short, long)]
        output: Option<String>,
    },
    
    /// Show image information
    Probe {
        /// Image file to analyze
        file: String,
    },
}

fn main() {
    // Initialize logger
    env_logger::init();
    
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Convert { input, output }) => {
            println!("Converting: {}", input);
            if let Some(out) = output {
                println!("Output to: {}", out);
            }
            println!("⚠️  Conversion not yet implemented - work in progress!");
        }
        Some(Commands::Probe { file }) => {
            println!("Probing file: {}", file);
            println!("⚠️  Probe not yet implemented - work in progress!");
        }
        None => {
            println!("Picalizer v{}", VERSION);
            println!("Use --help for usage information");
        }
    }
}

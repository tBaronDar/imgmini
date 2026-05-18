use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() {
    println!("╔══════════════════════════╗");
    println!("║       imgcrush v0.1      ║");
    println!("║   resize images to 25%   ║");
    println!("╚══════════════════════════╝");
    println!();

    println!("Mikrine tis ikones kata 75% sto ./input? [Y/n]");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    if input.trim().to_lowercase() != "y" {
        println!("Aborted.");
    }

    let input_dir = Path::new("input");
    if !input_dir.exists() {
        eprintln!("Error: ./input/ directory not found.");
        std::process::exit(1);
    }

    let output_dir = Path::new("output");
    if !output_dir.exists() {
        fs::create_dir_all(output_dir).expect("Failed to create ./output/ directory");
    }

    // Supported extensions
    let supported = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "tiff", "tif"];

    // Collect image files
    let entries: Vec<_> = fs::read_dir(input_dir)
        .expect("Failed to read ./input/")
        .filter_map(|e| e.ok())
        .filter(|e| {
            let path = e.path();
            if !path.is_file() {
                return false;
            }
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            supported.contains(&ext.as_str())
        })
        .collect();

    if entries.is_empty() {
        println!("No supported image files found in ./input/");
        println!("Supported formats: PNG, JPG, GIF, BMP, WEBP, TIFF");
        return;
    }

    println!();
    println!("Found {} image(s). Starting conversion...", entries.len());
    println!();
}

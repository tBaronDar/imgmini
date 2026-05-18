use image::imageops::FilterType;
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

    let mut success = 0;
    let mut failed = 0;

    for entry in &entries {
        let path = entry.path();
        let filename = path.file_name().unwrap().to_string_lossy();

        print!(
            "  [{}/{}] {} ... ",
            success + failed + 1,
            entries.len(),
            filename
        );
        io::stdout().flush().unwrap();

        match process_image(&path, output_dir) {
            Ok((orig_w, orig_h, new_w, new_h)) => {
                println!("✓  {}×{} → {}×{}", orig_w, orig_h, new_w, new_h);
                success += 1;
            }
            Err(e) => {
                println!("✗  Error: {}", e);
                failed += 1;
            }
        }
    }
    println!();
    println!("──────────────────────────────");
    println!(
        "Done. {} converted, {} failed. Check ./output/",
        success, failed
    );
}

fn process_image(input_path: &Path, output_dir: &Path) -> Result<(u32, u32, u32, u32), String> {
    let img = image::open(input_path).map_err(|e| e.to_string())?;

    let orig_w = img.width();
    let orig_h = img.height();

    let new_w = (orig_w as f32 * 0.25).round() as u32;
    let new_h = (orig_h as f32 * 0.25).round() as u32;

    // Lanczos3 = best quality downscaling
    let resized = img.resize(new_w, new_h, FilterType::Lanczos3);

    let filename = input_path.file_name().unwrap();
    let output_path = output_dir.join(filename);

    resized.save(&output_path).map_err(|e| e.to_string())?;

    Ok((orig_w, orig_h, new_w, new_h))
}

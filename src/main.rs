use photo_engine::{compress_to_target_size, CompressionError};

fn main() {
    let input_path = "assets/image-1007.jpg".to_string();
    let output_path = "assets/image-1007-output.jpg".to_string();
    let target_bytes = 100 * 1024;

    println!("Starting compression...");
    println!("Input: {}", input_path);
    println!("Target: {} KB", target_bytes / 1024);

    match compress_to_target_size(input_path, output_path.clone(), target_bytes) {
        Ok(result) => {
            let lower = target_bytes * 95 / 100;
            let upper = target_bytes * 105 / 100;
            let in_band = result.final_size_bytes >= lower && result.final_size_bytes <= upper;

            println!("\n=== Compression Result ===");
            println!("Final Size: {} bytes", result.final_size_bytes);
            println!("Quality Used: {}", result.quality_used);
            println!("Dimensions: {}x{}", result.width, result.height);
            println!("Compression Ratio: {:.2}", result.compression_ratio);
            println!("Time: {} ms", result.processing_time_ms);
            println!("Within ±5% band: {}", in_band);
            println!("Output saved to: {}", output_path);
        }
        Err(CompressionError::TargetUnreachable { target }) => {
            eprintln!("Failed: target {target} bytes unreachable");
            std::process::exit(1);
        }
        Err(err) => {
            eprintln!("Failed: {err}");
            std::process::exit(1);
        }
    }
}

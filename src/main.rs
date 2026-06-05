use image::ImageFormat;
use std::fs;
use std::io::Cursor;

fn main() {
    let input = "assets/input.jpg";
    let output = "assets/output.jpg";
    let target_kb = 100;
    let target_bytes = target_kb * 1024;

    compress_to_target_size(input, output, target_bytes);
}

fn compress_to_target_size(input: &str, output: &str, target_bytes: u64) {
    let img = image::open(input).expect("Failed to open image");

    let mut best_diff = u64::MAX;
    let mut best_buffer: Vec<u8> = Vec::new();

    let mut quality: u8 = 90;

    while quality > 5 {
        let mut buffer: Vec<u8> = Vec::new();
        let mut cursor = Cursor::new(&mut buffer);

        img.write_to(&mut cursor, ImageFormat::Jpeg)
            .expect("encode failed");

        let size = buffer.len() as u64;

        let diff = if size > target_bytes {
            size - target_bytes
        } else {
            target_bytes - size
        };

        if diff < best_diff {
            best_diff = diff;
            best_buffer = buffer.clone();
        }

        if size > target_bytes {
            quality -= 10;
        } else {
            break;
        }
    }

    fs::write(output, best_buffer).expect("write failed");

    println!("Done! Output saved to {}", output);
}
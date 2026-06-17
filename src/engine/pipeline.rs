use std::fs;
use std::time::Instant;

use crate::engine::binary_search;
use crate::engine::error::CompressionError;
use crate::engine::metrics::CompressionResult;
use crate::image::decode;

pub fn compress_to_target_size(
    input_path: String,
    output_path: String,
    target_bytes: u64,
) -> Result<CompressionResult, CompressionError> {
    let start = Instant::now();

    let original_size = fs::metadata(&input_path)?.len();
    let (img, format) = decode::load(&input_path)?;

    let (buffer, quality, width, height) =
        binary_search::compress_to_target(&img, format, target_bytes)?;

    fs::write(&output_path, &buffer)?;

    let processing_time_ms = start.elapsed().as_millis() as u64;

    Ok(CompressionResult::new(
        original_size,
        buffer.len() as u64,
        quality,
        width,
        height,
        processing_time_ms,
    ))
}

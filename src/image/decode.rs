use std::fs::File;
use std::io::Read;

use image::DynamicImage;

use crate::engine::error::CompressionError;
use crate::image::format::ImageFormat;

pub fn detect_format(path: &str) -> Result<ImageFormat, CompressionError> {
    if let Some(format) = ImageFormat::from_path(path) {
        return Ok(format);
    }

    let mut file = File::open(path)?;
    let mut header = [0u8; 16];
    let n = file.read(&mut header)?;
    ImageFormat::from_bytes(&header[..n])
        .ok_or_else(|| CompressionError::UnsupportedFormat(path.to_string()))
}

pub fn load(path: &str) -> Result<(DynamicImage, ImageFormat), CompressionError> {
    let format = detect_format(path)?;
    let img = image::open(path).map_err(|e| CompressionError::Decode(e.to_string()))?;
    Ok((img, format))
}

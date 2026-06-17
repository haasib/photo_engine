use image::{DynamicImage, RgbImage, RgbaImage};
use mozjpeg_rs::{Encoder, Preset};
use png::{BitDepth, ColorType, Encoder as PngEncoder};

use crate::engine::error::CompressionError;
use crate::image::format::ImageFormat;

pub fn encode_into(
    img: &DynamicImage,
    format: ImageFormat,
    quality: u32,
    buffer: &mut Vec<u8>,
) -> Result<(), CompressionError> {
    buffer.clear();
    match format {
        ImageFormat::Jpeg => encode_jpeg(img, quality, buffer),
        ImageFormat::Webp => encode_webp(img, quality, buffer),
        ImageFormat::Png => encode_png(img, quality, buffer),
    }
}

fn encode_jpeg(img: &DynamicImage, quality: u32, buffer: &mut Vec<u8>) -> Result<(), CompressionError> {
    let rgb = img.to_rgb8();
    let (width, height) = rgb.dimensions();

    let jpeg = Encoder::new(Preset::BaselineFastest)
        .quality(quality.clamp(1, 100) as u8)
        .encode_rgb(rgb.as_raw(), width, height)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    buffer.extend_from_slice(&jpeg);
    Ok(())
}

fn encode_webp(img: &DynamicImage, quality: u32, buffer: &mut Vec<u8>) -> Result<(), CompressionError> {
    let encoder = webp::Encoder::from_image(img)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    let memory = encoder.encode(quality.clamp(1, 100) as f32);
    buffer.extend_from_slice(&memory);
    Ok(())
}

fn encode_png(img: &DynamicImage, quality: u32, buffer: &mut Vec<u8>) -> Result<(), CompressionError> {
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();

    let pixels: Vec<imagequant::RGBA> = rgba
        .pixels()
        .map(|p| imagequant::RGBA::new(p[0], p[1], p[2], p[3]))
        .collect();

    let q = quality.clamp(1, 100) as u8;

    let mut liq = imagequant::Attributes::new();
    liq.set_speed(5)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;
    liq.set_quality(q, q)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    let mut liq_image = liq
        .new_image(&pixels[..], width as usize, height as usize, 0.0)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    let mut result = liq
        .quantize(&mut liq_image)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    result
        .set_dithering_level(0.0)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    let (palette, indices) = result
        .remapped(&mut liq_image)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    let mut palette_rgb = Vec::with_capacity(palette.len() * 3);
    let mut transparent_indices = Vec::new();
    for (i, color) in palette.iter().enumerate() {
        palette_rgb.extend_from_slice(&[color.r, color.g, color.b]);
        if color.a < 255 {
            transparent_indices.push((i as u8, color.a));
        }
    }

    let mut trns_chunk: Option<Vec<u8>> = None;
    if !transparent_indices.is_empty() {
        let mut trns = vec![255u8; palette.len()];
        for (idx, alpha) in transparent_indices {
            trns[idx as usize] = alpha;
        }
        trns_chunk = Some(trns);
    }

    let mut encoder = PngEncoder::new(buffer, width, height);
    encoder.set_color(ColorType::Indexed);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_palette(&palette_rgb);

    if let Some(ref trns) = trns_chunk {
        encoder.set_trns(trns);
    }

    let mut writer = encoder
        .write_header()
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    let index_bytes: Vec<u8> = indices.iter().map(|i| *i as u8).collect();
    writer
        .write_image_data(&index_bytes)
        .map_err(|e| CompressionError::Encode(e.to_string()))?;

    Ok(())
}

pub fn resize_rgb(source: &RgbImage, new_width: u32, new_height: u32) -> RgbImage {
    image::imageops::resize(source, new_width, new_height, image::imageops::FilterType::Lanczos3)
}

pub fn resize_rgba(source: &RgbaImage, new_width: u32, new_height: u32) -> RgbaImage {
    image::imageops::resize(source, new_width, new_height, image::imageops::FilterType::Lanczos3)
}

pub fn scaled_dimensions(source_width: u32, source_height: u32, scale: f64) -> (u32, u32) {
    let width = ((source_width as f64 * scale).round() as u32).max(1);
    let height = ((source_height as f64 * scale).round() as u32).max(1);
    (width, height)
}

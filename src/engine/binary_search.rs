use image::{DynamicImage, GenericImageView, RgbImage, RgbaImage};

use crate::engine::error::CompressionError;
use crate::image::encode::{encode_into, resize_rgb, resize_rgba, scaled_dimensions};
use crate::image::format::ImageFormat;

const MIN_SCALE: f64 = 0.05;
const SCALE_STEPS: u32 = 1000;

#[derive(Clone)]
struct Candidate {
    buffer: Vec<u8>,
    quality: u32,
    width: u32,
    height: u32,
}

pub fn compress_to_target(
    source: &DynamicImage,
    format: ImageFormat,
    target: u64,
) -> Result<(Vec<u8>, u32, u32, u32), CompressionError> {
    let (src_w, src_h) = source.dimensions();
    let rgb_source = source.to_rgb8();
    let rgba_source = if format == ImageFormat::Png {
        Some(source.to_rgba8())
    } else {
        None
    };

    let mut encode_buf = Vec::new();

    if let Some(candidate) = try_scale(
        &rgb_source,
        rgba_source.as_ref(),
        format,
        target,
        src_w,
        src_h,
        1.0,
        &mut encode_buf,
    )? {
        return Ok((
            candidate.buffer,
            candidate.quality,
            candidate.width,
            candidate.height,
        ));
    }

    encode_into(source, format, 1, &mut encode_buf)?;
    let min_quality_size = encode_buf.len() as u64;
    let mut high = SCALE_STEPS;
    if min_quality_size > target {
        let ratio = (target as f64 / min_quality_size as f64).sqrt();
        high = ((ratio * SCALE_STEPS as f64).clamp(MIN_SCALE * SCALE_STEPS as f64, SCALE_STEPS as f64))
            as u32;
    }

    let mut low = (MIN_SCALE * SCALE_STEPS as f64) as u32;
    let mut best: Option<Candidate> = None;

    while low <= high {
        let mid = (low + high) / 2;
        let scale = mid as f64 / SCALE_STEPS as f64;

        match try_scale(
            &rgb_source,
            rgba_source.as_ref(),
            format,
            target,
            src_w,
            src_h,
            scale,
            &mut encode_buf,
        )? {
            Some(candidate) => {
                best = Some(candidate);
                low = mid + 1;
            }
            None => {
                if mid == 0 {
                    break;
                }
                high = mid - 1;
            }
        }
    }

    best.map(|c| (c.buffer, c.quality, c.width, c.height))
        .ok_or(CompressionError::TargetUnreachable { target })
}

fn try_scale(
    rgb_source: &RgbImage,
    rgba_source: Option<&RgbaImage>,
    format: ImageFormat,
    target: u64,
    src_w: u32,
    src_h: u32,
    scale: f64,
    encode_buf: &mut Vec<u8>,
) -> Result<Option<Candidate>, CompressionError> {
    let (width, height) = scaled_dimensions(src_w, src_h, scale);

    let scaled: DynamicImage = if format == ImageFormat::Png {
        let rgba = rgba_source.expect("PNG source must have RGBA cache");
        DynamicImage::ImageRgba8(resize_rgba(rgba, width, height))
    } else {
        DynamicImage::ImageRgb8(resize_rgb(rgb_source, width, height))
    };

    search_quality(&scaled, format, target, encode_buf)
}

fn search_quality(
    img: &DynamicImage,
    format: ImageFormat,
    target: u64,
    encode_buf: &mut Vec<u8>,
) -> Result<Option<Candidate>, CompressionError> {
    let (width, height) = img.dimensions();
    let (lower, upper) = tolerance_bounds(target);

    let mut low = 1u32;
    let mut high = 100u32;

    let mut best_under_target: Option<Candidate> = None;
    let mut best_near_target: Option<(Candidate, u64)> = None;

    while low <= high {
        let mid = (low + high) / 2;

        encode_into(img, format, mid, encode_buf)?;
        let size = encode_buf.len() as u64;

        if is_within_tolerance(size, target) {
            return Ok(Some(Candidate {
                buffer: encode_buf.clone(),
                quality: mid,
                width,
                height,
            }));
        }

        let distance = size.abs_diff(target);
        let candidate = Candidate {
            buffer: encode_buf.clone(),
            quality: mid,
            width,
            height,
        };

        if best_near_target.as_ref().map_or(true, |(_, d)| distance < *d) {
            best_near_target = Some((candidate.clone(), distance));
        }

        if size > target {
            high = mid.saturating_sub(1);
        } else {
            best_under_target = Some(candidate);
            low = mid + 1;
        }
    }

    if let Some(candidate) = best_under_target {
        if candidate.buffer.len() as u64 >= lower {
            return Ok(Some(candidate));
        }
    }

    if let Some((candidate, _)) = best_near_target {
        let size = candidate.buffer.len() as u64;
        if size >= lower && size <= upper {
            return Ok(Some(candidate));
        }
    }

    Ok(None)
}

fn tolerance_bounds(target: u64) -> (u64, u64) {
    let lower = target.saturating_mul(95) / 100;
    let upper = target.saturating_mul(105) / 100;
    (lower, upper)
}

fn is_within_tolerance(size: u64, target: u64) -> bool {
    let (lower, upper) = tolerance_bounds(target);
    size >= lower && size <= upper
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageBuffer;

    fn gradient_image(size: u32) -> DynamicImage {
        let mut img: RgbImage = ImageBuffer::new(size, size);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            pixel[0] = (x * 4) as u8;
            pixel[1] = (y * 4) as u8;
            pixel[2] = ((x + y) * 2) as u8;
        }
        DynamicImage::ImageRgb8(img)
    }

    #[test]
    fn quality_search_hits_target_without_scaling() {
        let img = gradient_image(64);
        let mut buf = Vec::new();
        encode_into(&img, ImageFormat::Jpeg, 50, &mut buf).unwrap();
        let target = buf.len() as u64;

        let candidate = search_quality(&img, ImageFormat::Jpeg, target, &mut buf)
            .unwrap()
            .expect("expected in-tolerance result for small image");

        assert!(is_within_tolerance(candidate.buffer.len() as u64, target));
        assert!((1..=100).contains(&candidate.quality));
        assert_eq!(candidate.width, 64);
        assert_eq!(candidate.height, 64);
    }
}

#[derive(Debug, Clone)]
pub struct CompressionResult {
    pub final_size_bytes: u64,
    pub compression_ratio: f32,
    pub quality_used: u32,
    pub width: u32,
    pub height: u32,
    pub processing_time_ms: u64,
}

impl CompressionResult {
    pub fn new(
        original_size: u64,
        final_size_bytes: u64,
        quality: u32,
        width: u32,
        height: u32,
        processing_time_ms: u64,
    ) -> Self {
        let compression_ratio = if final_size_bytes > 0 {
            original_size as f32 / final_size_bytes as f32
        } else {
            0.0
        };

        Self {
            final_size_bytes,
            compression_ratio,
            quality_used: quality,
            width,
            height,
            processing_time_ms,
        }
    }
}

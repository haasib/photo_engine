mod engine;
mod image;

pub use engine::error::CompressionError;
pub use engine::metrics::CompressionResult;
pub use engine::pipeline::compress_to_target_size;

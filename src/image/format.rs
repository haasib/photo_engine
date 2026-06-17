use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
}

impl ImageFormat {
    pub fn from_path(path: &str) -> Option<Self> {
        let ext = Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());

        match ext.as_deref() {
            Some("jpg") | Some("jpeg") => Some(Self::Jpeg),
            Some("png") => Some(Self::Png),
            Some("webp") => Some(Self::Webp),
            _ => None,
        }
    }

    pub fn from_bytes(header: &[u8]) -> Option<Self> {
        if header.len() >= 3 && header[0] == 0xFF && header[1] == 0xD8 && header[2] == 0xFF {
            return Some(Self::Jpeg);
        }
        if header.len() >= 8
            && header[0..4] == [0x89, 0x50, 0x4E, 0x47]
            && header[4..8] == [0x0D, 0x0A, 0x1A, 0x0A]
        {
            return Some(Self::Png);
        }
        if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
            return Some(Self::Webp);
        }
        None
    }
}

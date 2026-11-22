//! Decoded RGBA image data for the software canvas and the renderer.

/// Decoded RGBA image data suitable for uploading to the renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl ImageData {
    /// Valid RGBA images can safely be sampled by the software canvas.
    pub fn is_valid(&self) -> bool {
        let pixels = (self.width as usize).checked_mul(self.height as usize);
        pixels.and_then(|p| p.checked_mul(4)) == Some(self.rgba.len())
            && self.width > 0
            && self.height > 0
    }

    pub fn decode_png(bytes: &[u8]) -> Result<Self, String> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("PNG decode: {e}"))?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buffer)
            .map_err(|e| format!("PNG decode: {e}"))?;
        let source = &buffer[..info.buffer_size()];
        let rgba: Vec<u8> = match info.color_type {
            png::ColorType::Rgba => source.to_vec(),
            png::ColorType::Rgb => source
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
            png::ColorType::Grayscale => source.iter().flat_map(|&g| [g, g, g, 255]).collect(),
            png::ColorType::GrayscaleAlpha => source
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[0], p[0], p[1]])
                .collect(),
            png::ColorType::Indexed => return Err("indexed PNG remained after expansion".into()),
        };
        let image = Self {
            width: info.width,
            height: info.height,
            rgba,
        };
        if image.is_valid() {
            Ok(image)
        } else {
            Err("PNG dimensions are invalid".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(color: png::ColorType, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, 1, 1);
        encoder.set_color(color);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(data)
            .unwrap();
        out
    }

    #[test]
    fn decodes_every_color_type_to_rgba() {
        let cases: [(png::ColorType, &[u8], [u8; 4]); 4] = [
            (png::ColorType::Rgba, &[1, 2, 3, 4], [1, 2, 3, 4]),
            (png::ColorType::Rgb, &[1, 2, 3], [1, 2, 3, 255]),
            (png::ColorType::Grayscale, &[9], [9, 9, 9, 255]),
            (png::ColorType::GrayscaleAlpha, &[9, 5], [9, 9, 9, 5]),
        ];
        for (color, data, expected) in cases {
            let image = ImageData::decode_png(&png_bytes(color, data)).unwrap();
            assert_eq!((image.width, image.height), (1, 1));
            assert_eq!(image.rgba, expected);
        }
    }

    #[test]
    fn rejects_garbage_and_inconsistent_buffers() {
        assert!(ImageData::decode_png(b"not a png").is_err());
        let bad = ImageData {
            width: 2,
            height: 2,
            rgba: vec![0; 4],
        };
        assert!(!bad.is_valid());
    }
}

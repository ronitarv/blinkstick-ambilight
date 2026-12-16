#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum PixelFormat {
    RGB,
    BGRx,
    BGRA,
    RGBx,
    RGBA,
}
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub format: PixelFormat,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn get_pixel(&self, x: usize, y: usize) -> [u8; 3] {
        assert!(x < self.width && y < self.height);

        let bytes_per_pixel = match self.format {
            PixelFormat::RGB => 3,
            _ => 4,
        };

        let offset = y * self.stride + x * bytes_per_pixel;

        let (r, g, b) = match self.format {
            PixelFormat::RGB => (
                self.pixels[offset],
                self.pixels[offset+1],
                self.pixels[offset+2],
            ),
            PixelFormat::BGRx | PixelFormat::BGRA => (
                self.pixels[offset+2],
                self.pixels[offset+1],
                self.pixels[offset],
            ),
            PixelFormat::RGBx | PixelFormat::RGBA => (
                self.pixels[offset],
                self.pixels[offset+1],
                self.pixels[offset+2],
            ),
        };

        [r, g, b]
    }
}
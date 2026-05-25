use crate::engine::framebuffer::Framebuffer;

struct FloodFill {
    pub img: Framebuffer,
    pub old: [u8; 4],
    pub neo: [u8; 4],
}

impl FloodFill {
    /// Creates a new [`FloodFill`].
    pub fn new(img: Framebuffer, old: [u8; 4], neo: [u8; 4]) -> Self {
        Self { img, old, neo }
    }

    pub fn flood(mut self, x: u32, y: u32) { 
        self.img.set_pixel(x, y, self.neo);

        if x > 0 && (self.img.get_pixel(x - 1, y) == self.old) {
            self.flood(x - 1, y);
        }

        else if y < self.img.height && (self.img.get_pixel(x, y + 1) == self.old) {
            self.flood(x, y + 1);
        }

        else if (x < self.img.width && (self.img.get_pixel(x + 1, y) == self.old)) {
            self.flood(x + 1, y);
        }

        else if y > 0 && (self.img.get_pixel(x, y - 1) == self.old) {
            self.flood(x, y - 1);
        }

    }
}

use crate::engine::framebuffer::Framebuffer;
// Os algoritmos abaixo DEVEM reusar draw_horizontal e draw_vertical de line.rs.
// (Reuso é exigência do PDF.)
#[allow(unused_imports)]
use crate::engine::algorithms::line::{draw_horizontal, draw_vertical};

/// Retângulo com borda apenas. Reusa retas horizontais e verticais.
pub fn outline(fb: &mut Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4]) {
    let (xa, xb) = (x0.min(x1), x0.max(x1));
    let (ya, yb) = (y0.min(y1), y0.max(y1));

    draw_horizontal(fb, xa, xb, ya, color);
    draw_horizontal(fb, xa, xb, yb, color);
    draw_vertical(fb, xa, ya, yb, color);
    draw_vertical(fb, xb, ya, yb, color);
}

/// Retângulo preenchido por varredura horizontal.
pub fn filled(fb: &mut Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4]) {
    let (xa, xb) = (x0.min(x1), x0.max(x1));
    let (ya, yb) = (y0.min(y1), y0.max(y1));

    for y in ya..=yb {
        draw_horizontal(fb, xa, xb, y, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: [u8; 4] = [255, 0, 0, 255];
    const BG: [u8; 4] = [0, 0, 0, 0];

    #[test]
    fn outline_corners_marked() {
        let mut fb = Framebuffer::new(10, 10);
        outline(&mut fb, 2, 2, 6, 5, C);
        assert_eq!(fb.get_pixel(2, 2), C, "canto sup-esq");
        assert_eq!(fb.get_pixel(6, 2), C, "canto sup-dir");
        assert_eq!(fb.get_pixel(2, 5), C, "canto inf-esq");
        assert_eq!(fb.get_pixel(6, 5), C, "canto inf-dir");
    }

    #[test]
    fn outline_borders_complete() {
        let mut fb = Framebuffer::new(10, 10);
        outline(&mut fb, 2, 2, 6, 5, C);
        // bordas horizontais
        for x in 2..=6 {
            assert_eq!(fb.get_pixel(x, 2), C);
            assert_eq!(fb.get_pixel(x, 5), C);
        }
        // bordas verticais
        for y in 2..=5 {
            assert_eq!(fb.get_pixel(2, y), C);
            assert_eq!(fb.get_pixel(6, y), C);
        }
    }

    #[test]
    fn outline_interior_empty() {
        let mut fb = Framebuffer::new(10, 10);
        outline(&mut fb, 2, 2, 6, 5, C);
        for y in 3..=4 {
            for x in 3..=5 {
                assert_eq!(
                    fb.get_pixel(x, y),
                    BG,
                    "interior ({}, {}) deveria estar vazio",
                    x,
                    y
                );
            }
        }
    }

    #[test]
    fn outline_accepts_reverse_order() {
        let mut fb = Framebuffer::new(10, 10);
        outline(&mut fb, 6, 5, 2, 2, C);
        assert_eq!(fb.get_pixel(2, 2), C);
        assert_eq!(fb.get_pixel(6, 5), C);
    }

    #[test]
    fn filled_fills_interior() {
        let mut fb = Framebuffer::new(10, 10);
        filled(&mut fb, 1, 1, 4, 4, C);
        for y in 1..=4 {
            for x in 1..=4 {
                assert_eq!(
                    fb.get_pixel(x, y),
                    C,
                    "({}, {}) deveria estar pintado",
                    x,
                    y
                );
            }
        }
    }

    #[test]
    fn filled_does_not_leak() {
        let mut fb = Framebuffer::new(10, 10);
        filled(&mut fb, 3, 3, 5, 5, C);
        assert_eq!(fb.get_pixel(2, 3), BG);
        assert_eq!(fb.get_pixel(6, 3), BG);
        assert_eq!(fb.get_pixel(3, 2), BG);
        assert_eq!(fb.get_pixel(3, 6), BG);
    }
}

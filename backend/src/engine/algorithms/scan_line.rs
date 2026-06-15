use crate::engine::algorithms::line::draw_horizontal;
use crate::engine::framebuffer::Framebuffer;

/// Vértice 2D em coordenadas inteiras de pixel.
pub type Vertex = (i32, i32);

/// Scan line para polígonos (convexos ou côncavos), tratando arestas
/// horizontais e usando paridade half-open nas demais.
pub fn scan_line(fb: &mut Framebuffer, vertices: &[Vertex], color: [u8; 4]) {
    if vertices.len() < 3 {
        return;
    }
    let h = fb.height as i32;
    let y_min = vertices.iter().map(|&(_, y)| y).min().unwrap();
    let y_max = vertices.iter().map(|&(_, y)| y).max().unwrap();
    let y_start = y_min.max(0);
    let y_end = y_max.min(h - 1);

    for y in y_start..=y_end {
        let mut xs: Vec<i32> = Vec::new();
        for i in 0..vertices.len() {
            let (x0, y0) = vertices[i];
            let (x1, y1) = vertices[(i + 1) % vertices.len()];

            if y0 == y1 {
                if y == y0 {
                    draw_horizontal(fb, x0, x1, y0, color);
                }
                continue;
            }

            let (ya, xa, yb, xb) = if y0 < y1 {
                (y0, x0, y1, x1)
            } else {
                (y1, x1, y0, x0)
            };
            if y >= ya && y < yb {
                let t = (y - ya) as f64 / (yb - ya) as f64;
                let x = (xa as f64 + t * (xb - xa) as f64).round() as i32;
                xs.push(x);
            }
        }
        xs.sort();
        let mut k = 0;
        while k + 1 < xs.len() {
            draw_horizontal(fb, xs[k], xs[k + 1], y, color);
            k += 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: [u8; 4] = [100, 200, 255, 255];
    const BG: [u8; 4] = [0, 0, 0, 0];

    fn count_color(fb: &Framebuffer, color: [u8; 4]) -> u32 {
        let mut n = 0;
        for y in 0..fb.height {
            for x in 0..fb.width {
                if fb.get_pixel(x, y) == color {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn axis_aligned_square_fills_entirely() {
        // Quadrado com TODAS as arestas paralelas aos eixos:
        // (2,2), (6,2), (6,6), (2,6) — base e topo horizontais.
        let mut fb = Framebuffer::new(10, 10);
        fb.clear_with(BG);
        let sq = [(2, 2), (6, 2), (6, 6), (2, 6)];
        scan_line(&mut fb, &sq, C);
        // todo o interior + bordas devem estar pintados (5×5 = 25 pixels)
        for y in 2..=6 {
            for x in 2..=6 {
                assert_eq!(fb.get_pixel(x, y), C, "({},{}) não pintado", x, y);
            }
        }
        assert_eq!(fb.get_pixel(0, 0), BG);
        assert_eq!(fb.get_pixel(7, 7), BG);
    }

    #[test]
    fn triangle_with_horizontal_base() {
        let mut fb = Framebuffer::new(12, 12);
        fb.clear_with(BG);
        let tri = [(1, 1), (9, 1), (5, 9)];
        scan_line(&mut fb, &tri, C);
        // Topo
        assert_eq!(fb.get_pixel(5, 8), C);
        // Base horizontal y=1 inteira de x=1 a x=9
        for x in 1..=9 {
            assert_eq!(fb.get_pixel(x, 1), C, "base horizontal ({}, 1)", x);
        }
    }

    #[test]
    fn convex_diamond_no_horizontals() {
        let mut fb = Framebuffer::new(11, 11);
        fb.clear_with(BG);
        let diamond = [(5, 1), (9, 5), (5, 9), (1, 5)];
        scan_line(&mut fb, &diamond, C);
        assert_eq!(fb.get_pixel(5, 5), C, "centro do losango");
        assert_eq!(fb.get_pixel(5, 3), C, "perto do topo");
        assert_eq!(fb.get_pixel(0, 0), BG, "fora");
        assert_eq!(fb.get_pixel(10, 10), BG, "fora");
    }

    #[test]
    fn does_not_leak_outside_polygon() {
        let mut fb = Framebuffer::new(15, 15);
        fb.clear_with(BG);
        let tri = [(3, 3), (10, 3), (6, 10)];
        scan_line(&mut fb, &tri, C);
        assert_eq!(fb.get_pixel(0, 0), BG);
        assert_eq!(fb.get_pixel(14, 0), BG);
        assert_eq!(fb.get_pixel(0, 14), BG);
        assert_eq!(fb.get_pixel(14, 14), BG);
    }

    #[test]
    fn empty_input_is_safe() {
        let mut fb = Framebuffer::new(5, 5);
        fb.clear_with(BG);
        scan_line(&mut fb, &[], C);
        scan_line(&mut fb, &[(1, 1)], C);
        scan_line(&mut fb, &[(1, 1), (3, 3)], C);
        assert_eq!(count_color(&fb, C), 0);
    }
}

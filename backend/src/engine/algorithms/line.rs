use crate::engine::framebuffer::Framebuffer;


/// Divide o segmento ao meio até que os extremos estejam a no máximo 1 pixel
/// de distância, então registra ambos os pontos.
pub fn midpoint_recursive(x0: f64, y0: f64, x1: f64, y1: f64, pixels: &mut Vec<(i32, i32)>) {
    if (x0 - x1).abs() <= 1.0 && (y0 - y1).abs() <= 1.0 {
        pixels.push((x0.round() as i32, y0.round() as i32));
        pixels.push((x1.round() as i32, y1.round() as i32));
    } else {
        let mx = (x0 + x1) / 2.0;
        let my = (y0 + y1) / 2.0;
        midpoint_recursive(x0, y0, mx, my, pixels);
        midpoint_recursive(mx, my, x1, y1, pixels);
    }
}


/// Plot seguro: ignora pixels com coordenadas negativas.
pub fn plot(fb: &mut Framebuffer, x: i32, y: i32, color: [u8; 4]) {
    if x >= 0 && y >= 0 {
        fb.set_pixel(x as u32, y as u32, color);
    }
}

pub fn draw_horizontal(fb: &mut Framebuffer, x0: i32, x1: i32, y: i32, color: [u8; 4]) {
    let min = x0.min(x1);
    let max = x0.max(x1);
    for x in min..=max {
        plot(fb, x, y, color);
    }
}

pub fn draw_vertical(fb: &mut Framebuffer, x: i32, y0: i32, y1: i32, color: [u8; 4]) {
    let min = y0.min(y1);
    let max = y0.max(y1);
    for y in min..=max {
        plot(fb, x, y, color);
    }
}

/// DDA (Digital Differential Analyzer): rasterização por incrementos em float.
pub fn draw_dda(fb: &mut Framebuffer, x0: f64, y0: f64, x1: f64, y1: f64, color: [u8; 4]) {
    let dx = x1 - x0;
    let dy = y1 - y0;

    let steps = dx.abs().max(dy.abs());
    if steps < 1.0 {
        plot(fb, x0.round() as i32, y0.round() as i32, color);
    } else {
        let inc_x = dx / steps;
        let inc_y = dy / steps;

        let (mut x, mut y) = (x0, y0);
        for _ in 0..=(steps.round() as i32) {
            plot(fb, x.round() as i32, y.round() as i32, color);
            x += inc_x;
            y += inc_y;
        }
    }
}

/// Bresenham para reta — versão inteira generalizada (todos os 8 octantes).
pub fn draw_bresenham(fb: &mut Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4]) {
    match (x0, x1, y0, y1) {
        (x0, x1, _, _) if x0 == x1 => draw_vertical(fb, x0, y0, y1, color),
        (_, _, y0, y1) if y0 == y1 => draw_horizontal(fb, x0, x1, y0, color),
        (_, _, _, _) => {
            let dx = (x1 - x0).abs();
            let dy = (y1 - y0).abs();

            let sig_x = (x1 - x0).signum();
            let sig_y = (y1 - y0).signum();
            let mut err = dx - dy;

            let (mut x, mut y) = (x0, y0);
            loop {
                plot(fb, x, y, color);
                if (x, y) == (x1, y1) {
                    break;
                }

                let e2 = 2 * err;
                if e2 > -dy {
                    err -= dy;
                    x += sig_x;
                }
                if e2 < dx {
                    err += dx;
                    y += sig_y;
                }
            }
        }
    }
}

// ─── Testes ────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_fb() -> Framebuffer {
        Framebuffer::new(16, 16)
    }

    const C: [u8; 4] = [255, 255, 255, 255];

    // ── horizontal ──────────────────────────────────────────────────

    #[test]
    fn horizontal_writes_each_pixel() {
        let mut fb = make_fb();
        draw_horizontal(&mut fb, 2, 5, 4, C);
        for x in 2..=5 {
            assert_eq!(fb.get_pixel(x, 4), C, "pixel ({}, 4)", x);
        }
    }

    #[test]
    fn horizontal_works_in_reverse_order() {
        let mut fb = make_fb();
        draw_horizontal(&mut fb, 7, 3, 1, C);
        for x in 3..=7 {
            assert_eq!(fb.get_pixel(x, 1), C);
        }
    }

    #[test]
    fn horizontal_single_pixel() {
        let mut fb = make_fb();
        draw_horizontal(&mut fb, 5, 5, 8, C);
        assert_eq!(fb.get_pixel(5, 8), C);
    }

    // ── vertical ────────────────────────────────────────────────────

    #[test]
    fn vertical_writes_each_pixel() {
        let mut fb = make_fb();
        draw_vertical(&mut fb, 3, 1, 6, C);
        for y in 1..=6 {
            assert_eq!(fb.get_pixel(3, y), C, "pixel (3, {})", y);
        }
    }

    #[test]
    fn vertical_works_in_reverse_order() {
        let mut fb = make_fb();
        draw_vertical(&mut fb, 2, 9, 4, C);
        for y in 4..=9 {
            assert_eq!(fb.get_pixel(2, y), C);
        }
    }

    // ── DDA ─────────────────────────────────────────────────────────

    #[test]
    fn dda_diagonal_45_degrees() {
        let mut fb = make_fb();
        draw_dda(&mut fb, 0.0, 0.0, 5.0, 5.0, C);
        for i in 0..=5 {
            assert_eq!(fb.get_pixel(i, i), C, "diagonal pixel ({}, {})", i, i);
        }
    }

    #[test]
    fn dda_horizontal_via_unequal_slope() {
        let mut fb = make_fb();
        draw_dda(&mut fb, 1.0, 3.0, 6.0, 3.0, C);
        for x in 1..=6 {
            assert_eq!(fb.get_pixel(x, 3), C);
        }
    }

    #[test]
    fn dda_endpoints_match() {
        let mut fb = make_fb();
        draw_dda(&mut fb, 2.0, 1.0, 9.0, 4.0, C);
        assert_eq!(fb.get_pixel(2, 1), C, "start endpoint");
        assert_eq!(fb.get_pixel(9, 4), C, "end endpoint");
    }

    // ── Bresenham ───────────────────────────────────────────────────

    #[test]
    fn bresenham_diagonal_45_degrees() {
        let mut fb = make_fb();
        draw_bresenham(&mut fb, 0, 0, 5, 5, C);
        for i in 0..=5 {
            assert_eq!(fb.get_pixel(i, i), C);
        }
    }

    #[test]
    fn bresenham_endpoints_match() {
        let mut fb = make_fb();
        draw_bresenham(&mut fb, 1, 1, 3, 9, C);
        assert_eq!(fb.get_pixel(1, 1), C, "start endpoint");
        assert_eq!(fb.get_pixel(3, 9), C, "end endpoint");
    }

    #[test]
    fn bresenham_handles_negative_direction() {
        let mut fb = make_fb();
        draw_bresenham(&mut fb, 8, 2, 2, 8, C);
        assert_eq!(fb.get_pixel(8, 2), C);
        assert_eq!(fb.get_pixel(2, 8), C);
    }

    #[test]
    fn bresenham_delegates_horizontal() {
        let mut fb = make_fb();
        draw_bresenham(&mut fb, 1, 5, 6, 5, C);
        for x in 1..=6 {
            assert_eq!(fb.get_pixel(x, 5), C);
        }
    }

    #[test]
    fn bresenham_delegates_vertical() {
        let mut fb = make_fb();
        draw_bresenham(&mut fb, 4, 1, 4, 7, C);
        for y in 1..=7 {
            assert_eq!(fb.get_pixel(4, y), C);
        }
    }

    #[test]
    fn bresenham_no_gaps_steep_slope() {
        let mut fb = Framebuffer::new(20, 20);
        draw_bresenham(&mut fb, 1, 1, 5, 15, C);
        // garante continuidade vertical: pra cada y, ao menos um x foi marcado
        for y in 1..=15 {
            let mut found = false;
            for x in 0..20 {
                if fb.get_pixel(x, y) == C {
                    found = true;
                    break;
                }
            }
            assert!(found, "y={} sem pixels — reta tem furo", y);
        }
    }
}

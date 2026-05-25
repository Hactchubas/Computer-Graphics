use crate::engine::framebuffer::Framebuffer;

/// Plot seguro: ignora coordenadas negativas.
fn plot(fb: &mut Framebuffer, x: i32, y: i32, color: [u8; 4]) {
    if x >= 0 && y >= 0 {
        fb.set_pixel(x as u32, y as u32, color);
    }
}

/// Plota os 8 pontos simétricos de um círculo centrado em (cx, cy).
pub fn plot_8(fb: &mut Framebuffer, cx: i32, cy: i32, x: i32, y: i32, color: [u8; 4]) {
    plot(fb, cx + x, cy + y, color);
    plot(fb, cx - x, cy + y, color);
    plot(fb, cx + x, cy - y, color);
    plot(fb, cx - x, cy - y, color);
    plot(fb, cx + y, cy + x, color);
    plot(fb, cx - y, cy + x, color);
    plot(fb, cx + y, cy - x, color);
    plot(fb, cx - y, cy - x, color);
}

/// Algoritmo iterativo ingênuo: "DDA para o círculo"
/// usando coordenadas polares.
pub fn circle_angular(fb: &mut Framebuffer, cx: i32, cy: i32, r: i32, color: [u8; 4]) {
    if r <= 0 {
        plot(fb, cx, cy, color);
        return;
    }

    let step : f64 = 1.0 / r as f64;
    let limit = std::f64::consts::FRAC_PI_4;

    let mut teta : f64 = 0.0;
    while teta <= limit + step/2.0 {
        let x = r as f64 * teta.cos();
        let y = r as f64 * teta.sin();
        plot_8(fb, cx, cy, x.round() as i32, y.round() as i32, color);

        teta += step;
    }
}

/// Bresenham para Círculos
pub fn circle_bresenham(fb: &mut Framebuffer, cx: i32, cy: i32, r: i32, color: [u8; 4]) {
    if r <= 0 {
        plot(fb, cx, cy, color);
        return;
    }

    let mut x = r;
    let mut y = 0;
    let mut dm = 3 - 2 * r;

    while x >= y {
        plot_8(fb, cx, cy, x, y, color);
        if dm < 0 {
            dm += 2 * y + 3;
        } else {
            dm += 2 * (y - x) + 5;
            x -= 1;
        }
        y += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: [u8; 4] = [200, 100, 50, 255];

    fn assert_cardinal_points(fb: &Framebuffer, cx: u32, cy: u32, r: u32) {
        assert_eq!(fb.get_pixel(cx + r, cy), C, "leste");
        assert_eq!(fb.get_pixel(cx - r, cy), C, "oeste");
        assert_eq!(fb.get_pixel(cx, cy + r), C, "sul");
        assert_eq!(fb.get_pixel(cx, cy - r), C, "norte");
    }

    // ── plot_8 ──────────────────────────────────────────────────────

    #[test]
    fn plot_8_reflects_in_eight_octants() {
        let mut fb = Framebuffer::new(20, 20);
        plot_8(&mut fb, 10, 10, 3, 1, C);
        assert_eq!(fb.get_pixel(13, 11), C);
        assert_eq!(fb.get_pixel(7, 11), C);
        assert_eq!(fb.get_pixel(13, 9), C);
        assert_eq!(fb.get_pixel(7, 9), C);
        assert_eq!(fb.get_pixel(11, 13), C);
        assert_eq!(fb.get_pixel(9, 13), C);
        assert_eq!(fb.get_pixel(11, 7), C);
        assert_eq!(fb.get_pixel(9, 7), C);
    }

    // ── circle_angular ──────────────────────────────────────────────

    #[test]
    fn angular_marks_cardinal_points() {
        let mut fb = Framebuffer::new(30, 30);
        circle_angular(&mut fb, 15, 15, 10, C);
        assert_cardinal_points(&fb, 15, 15, 10);
    }

    #[test]
    fn angular_radius_one_pixel() {
        let mut fb = Framebuffer::new(10, 10);
        circle_angular(&mut fb, 5, 5, 1, C);
        // pelo menos os 4 pontos cardeais devem estar marcados
        assert_eq!(fb.get_pixel(6, 5), C);
        assert_eq!(fb.get_pixel(4, 5), C);
        assert_eq!(fb.get_pixel(5, 6), C);
        assert_eq!(fb.get_pixel(5, 4), C);
    }

    #[test]
    fn angular_no_gaps_around_circle() {
        let mut fb = Framebuffer::new(40, 40);
        circle_angular(&mut fb, 20, 20, 12, C);
        // para todo y entre cy-r e cy+r, alguma coluna deve estar marcada
        for y in 8..=32u32 {
            let mut found = false;
            for x in 0..40u32 {
                if fb.get_pixel(x, y) == C {
                    found = true;
                    break;
                }
            }
            assert!(found, "y={} sem pixels no círculo", y);
        }
    }

    // ── circle_bresenham ────────────────────────────────────────────

    #[test]
    fn bresenham_marks_cardinal_points() {
        let mut fb = Framebuffer::new(30, 30);
        circle_bresenham(&mut fb, 15, 15, 10, C);
        assert_cardinal_points(&fb, 15, 15, 10);
    }

    #[test]
    fn bresenham_radius_zero_plots_center_only() {
        let mut fb = Framebuffer::new(5, 5);
        circle_bresenham(&mut fb, 2, 2, 0, C);
        assert_eq!(fb.get_pixel(2, 2), C);
        // nenhum pixel adjacente
        assert_ne!(fb.get_pixel(3, 2), C);
        assert_ne!(fb.get_pixel(1, 2), C);
    }

    #[test]
    fn bresenham_no_gaps_around_circle() {
        let mut fb = Framebuffer::new(40, 40);
        circle_bresenham(&mut fb, 20, 20, 12, C);
        for y in 8..=32u32 {
            let mut found = false;
            for x in 0..40u32 {
                if fb.get_pixel(x, y) == C {
                    found = true;
                    break;
                }
            }
            assert!(found, "y={} sem pixels no círculo", y);
        }
    }

    #[test]
    fn bresenham_radius_3_known_shape() {
        // raio pequeno tem forma bem definida; checa alguns pontos esperados
        let mut fb = Framebuffer::new(10, 10);
        circle_bresenham(&mut fb, 5, 5, 3, C);
        // cardeais
        assert_eq!(fb.get_pixel(8, 5), C);
        assert_eq!(fb.get_pixel(2, 5), C);
        assert_eq!(fb.get_pixel(5, 8), C);
        assert_eq!(fb.get_pixel(5, 2), C);
    }
}

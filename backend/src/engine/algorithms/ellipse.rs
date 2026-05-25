use crate::engine::framebuffer::Framebuffer;

/// Plot seguro: ignora coordenadas negativas.
fn plot(fb: &mut Framebuffer, x: i32, y: i32, color: [u8; 4]) {
    if x >= 0 && y >= 0 {
        fb.set_pixel(x as u32, y as u32, color);
    }
}

/// Plota os 4 pontos simétricos da elipse centrada em (cx, cy).
///
/// **Conceito:** A elipse tem simetria 4-vias (não 8 como o círculo, porque
/// rx ≠ ry quebra a simetria diagonal). Calcule (x, y) em um quadrante e
/// reflita nos 4 quadrantes.
///
/// **Pseudocódigo:**
/// - plote (cx + x, cy + y)
/// - plote (cx - x, cy + y)
/// - plote (cx + x, cy - y)
/// - plote (cx - x, cy - y)
pub fn plot_4(fb: &mut Framebuffer, cx: i32, cy: i32, x: i32, y: i32, color: [u8; 4]) {
    plot(fb, cx + x, cy + y, color);
    plot(fb, cx - x, cy + y, color);
    plot(fb, cx + x, cy - y, color);
    plot(fb, cx - x, cy - y, color);
}

/// Algoritmo geral (paramétrico): amostragem por cos/sin da elipse.
///
/// **Conceito-chave:** Parametrize x = cx + rx·cos(θ), y = cy + ry·sin(θ).
/// Passo angular Δθ ≈ 1 / max(rx, ry) garante que entre amostras o arco
/// percorrido seja ≤ 1 pixel. Por simetria 4-vias, basta varrer θ de 0 até π/2.
///
/// **Pseudocódigo:**
/// 1. Se rx ≤ 0 ou ry ≤ 0, plote (cx, cy) e retorne.
/// 2. step = 1.0 / max(rx, ry).
/// 3. limit = π/2.
/// 4. Para θ de 0 até limit (com tolerância step/2):
///        x = round(rx · cos(θ))
///        y = round(ry · sin(θ))
///        plot_4(fb, cx, cy, x, y, color)
pub fn ellipse_general(fb: &mut Framebuffer, cx: i32, cy: i32, rx: i32, ry: i32, color: [u8; 4]) {
    if rx <= 0 || ry <= 0 {
        plot(fb, cx, cy, color);
        return;
    }

    let rxf = rx as f64;
    let ryf = ry as f64;
    let step = 1.0 / rxf.max(ryf);
    let limit = std::f64::consts::FRAC_PI_2;

    let mut theta = 0.0_f64;
    while theta <= limit + step / 2.0 {
        let x = (rxf * theta.cos()).round() as i32;
        let y = (ryf * theta.sin()).round() as i32;
        plot_4(fb, cx, cy, x, y, color);
        theta += step;
    }
}

/// Midpoint Bresenham para elipse — divide o primeiro quadrante em 2 regiões.
///
/// **Conceito-chave:** No primeiro quadrante, a tangente da elipse muda de
/// direção predominantemente vertical (Região I, perto do polo norte) para
/// horizontal (Região II, perto do polo leste). O critério de troca é
/// quando a derivada implícita passa de |dy/dx| < 1 para > 1:
///     2·ry²·x  ≥  2·rx²·y
///
/// **Notação:** rx² = a, ry² = b para enxugar.
///
/// **Pseudocódigo (Região I — parte de cima):**
/// 1. x = 0; y = ry.
/// 2. d1 = ry² - rx²·ry + 0.25·rx²
///         (forma inteira: d1 = ry² - rx²·ry + rx²/4 — pode usar f64)
/// 3. Enquanto 2·ry²·x < 2·rx²·y:
///        plot_4(fb, cx, cy, x, y, color)
///        se d1 < 0:
///             d1 += ry²·(2x + 3)
///        senão:
///             d1 += ry²·(2x + 3) + rx²·(-2y + 2)
///             y -= 1
///        x += 1
///
/// **Pseudocódigo (Região II — parte da direita):**
/// 4. d2 = ry²·(x + 0.5)² + rx²·(y - 1)² - rx²·ry²
/// 5. Enquanto y ≥ 0:
///        plot_4(fb, cx, cy, x, y, color)
///        se d2 > 0:
///             d2 += rx²·(-2y + 3)
///        senão:
///             d2 += ry²·(2x + 2) + rx²·(-2y + 3)
///             x += 1
///        y -= 1
///
/// **Dica:** use f64 nas variáveis de decisão para evitar overflow com raios
/// grandes; as variáveis x, y permanecem i32.
pub fn ellipse_bresenham(fb: &mut Framebuffer, cx: i32, cy: i32, rx: i32, ry: i32, color: [u8; 4]) {
    if rx <= 0 || ry <= 0 {
        plot(fb, cx, cy, color);
        return;
    }

    let rxf = rx as f64;
    let ryf = ry as f64;
    let rx2 = rxf * rxf;
    let ry2 = ryf * ryf;

    // ── Região I: do polo norte até onde |slope| = 1 ──
    let mut x = 0i32;
    let mut y = ry;
    let mut d1 = ry2 - rx2 * ryf + 0.25 * rx2;

    while 2.0 * ry2 * (x as f64) < 2.0 * rx2 * (y as f64) {
        plot_4(fb, cx, cy, x, y, color);
        if d1 < 0.0 {
            d1 += ry2 * (2.0 * (x as f64) + 3.0);
        } else {
            d1 += ry2 * (2.0 * (x as f64) + 3.0) + rx2 * (-2.0 * (y as f64) + 2.0);
            y -= 1;
        }
        x += 1;
    }

    // ── Região II: até alcançar o equador ──
    let mut d2 = ry2 * (x as f64 + 0.5).powi(2)
        + rx2 * (y as f64 - 1.0).powi(2)
        - rx2 * ry2;

    while y >= 0 {
        plot_4(fb, cx, cy, x, y, color);
        if d2 > 0.0 {
            d2 += rx2 * (-2.0 * (y as f64) + 3.0);
        } else {
            d2 += ry2 * (2.0 * (x as f64) + 2.0) + rx2 * (-2.0 * (y as f64) + 3.0);
            x += 1;
        }
        y -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: [u8; 4] = [50, 150, 200, 255];

    fn assert_cardinal_points(fb: &Framebuffer, cx: u32, cy: u32, rx: u32, ry: u32) {
        assert_eq!(fb.get_pixel(cx + rx, cy), C, "leste");
        assert_eq!(fb.get_pixel(cx - rx, cy), C, "oeste");
        assert_eq!(fb.get_pixel(cx, cy + ry), C, "sul");
        assert_eq!(fb.get_pixel(cx, cy - ry), C, "norte");
    }

    fn assert_no_horizontal_gaps(fb: &Framebuffer, cy: u32, ry: u32, w: u32) {
        for y in (cy - ry)..=(cy + ry) {
            let mut found = false;
            for x in 0..w {
                if fb.get_pixel(x, y) == C {
                    found = true;
                    break;
                }
            }
            assert!(found, "y={} sem pixels na elipse", y);
        }
    }

    // ── plot_4 ──────────────────────────────────────────────────────

    #[test]
    fn plot_4_reflects_in_four_quadrants() {
        let mut fb = Framebuffer::new(20, 20);
        plot_4(&mut fb, 10, 10, 3, 2, C);
        assert_eq!(fb.get_pixel(13, 12), C);
        assert_eq!(fb.get_pixel(7, 12), C);
        assert_eq!(fb.get_pixel(13, 8), C);
        assert_eq!(fb.get_pixel(7, 8), C);
    }

    // ── ellipse_general ─────────────────────────────────────────────

    #[test]
    fn general_marks_cardinal_points() {
        let mut fb = Framebuffer::new(50, 30);
        ellipse_general(&mut fb, 25, 15, 12, 8, C);
        assert_cardinal_points(&fb, 25, 15, 12, 8);
    }

    #[test]
    fn general_no_gaps_wide_ellipse() {
        let mut fb = Framebuffer::new(60, 30);
        ellipse_general(&mut fb, 30, 15, 20, 7, C);
        assert_no_horizontal_gaps(&fb, 15, 7, 60);
    }

    #[test]
    fn general_no_gaps_tall_ellipse() {
        let mut fb = Framebuffer::new(30, 60);
        ellipse_general(&mut fb, 15, 30, 7, 20, C);
        assert_no_horizontal_gaps(&fb, 30, 20, 30);
    }

    // ── ellipse_bresenham ───────────────────────────────────────────

    #[test]
    fn bresenham_marks_cardinal_points() {
        let mut fb = Framebuffer::new(50, 30);
        ellipse_bresenham(&mut fb, 25, 15, 12, 8, C);
        assert_cardinal_points(&fb, 25, 15, 12, 8);
    }

    #[test]
    fn bresenham_no_gaps_wide_ellipse() {
        let mut fb = Framebuffer::new(60, 30);
        ellipse_bresenham(&mut fb, 30, 15, 20, 7, C);
        assert_no_horizontal_gaps(&fb, 15, 7, 60);
    }

    #[test]
    fn bresenham_no_gaps_tall_ellipse() {
        let mut fb = Framebuffer::new(30, 60);
        ellipse_bresenham(&mut fb, 15, 30, 7, 20, C);
        assert_no_horizontal_gaps(&fb, 30, 20, 30);
    }

    #[test]
    fn bresenham_circle_equals_radii_match() {
        // rx == ry deve produzir um círculo (verifica pontos cardeais)
        let mut fb = Framebuffer::new(30, 30);
        ellipse_bresenham(&mut fb, 15, 15, 8, 8, C);
        assert_cardinal_points(&fb, 15, 15, 8, 8);
    }
}

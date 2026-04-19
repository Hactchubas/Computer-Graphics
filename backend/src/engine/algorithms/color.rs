use crate::engine::framebuffer::Framebuffer;

// ─── Color Spaces ────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorSpace {
    YCbCr,
    HSV,
    HSL,
    CMYK,
}

impl ColorSpace {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "ycbcr" => Some(Self::YCbCr),
            "hsv" => Some(Self::HSV),
            "hsl" => Some(Self::HSL),
            "cmyk" => Some(Self::CMYK),
            _ => None,
        }
    }
}

/// Converte RGB → espaço → RGB (roundtrip com quantização).
fn convert_roundtrip(r: u8, g: u8, b: u8, space: ColorSpace) -> (u8, u8, u8) {
    match space {
        ColorSpace::YCbCr => {
            let (y, cb, cr) = rgb_to_ycbcr(r, g, b);
            ycbcr_to_rgb(y, cb, cr)
        }
        ColorSpace::HSV => {
            let (h, s, v) = rgb_to_hsv(r, g, b);
            hsv_to_rgb(h, s, v)
        }
        ColorSpace::HSL => {
            let (h, s, l) = rgb_to_hsl(r, g, b);
            hsl_to_rgb(h, s, l)
        }
        ColorSpace::CMYK => {
            let (c, m, y, k) = rgb_to_cmyk(r, g, b);
            cmyk_to_rgb(c, m, y, k)
        }
    }
}

// ─── RGB ↔ YCbCr (BT.601) ───────────────────────────────────────────

pub fn rgb_to_ycbcr(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let (rf, gf, bf) = (r as f64, g as f64, b as f64);

    let y = (0.299 * rf + 0.587 * gf + 0.114 * bf).round().clamp(0.0, 255.0) as u8;
    let cb = (-0.169 * rf - 0.331 * gf + 0.500 * bf + 128.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    let cr = (0.500 * rf - 0.419 * gf - 0.081 * bf + 128.0)
        .round()
        .clamp(0.0, 255.0) as u8;

    (y, cb, cr)
}

pub fn ycbcr_to_rgb(y: u8, cb: u8, cr: u8) -> (u8, u8, u8) {
    let (yf, cbf, crf) = (y as f64, cb as f64 - 128.0, cr as f64 - 128.0);

    let r = (yf + 1.402 * crf).round().clamp(0.0, 255.0) as u8;
    let g = (yf - 0.344 * cbf - 0.714 * crf).round().clamp(0.0, 255.0) as u8;
    let b = (yf + 1.772 * cbf).round().clamp(0.0, 255.0) as u8;

    (r, g, b)
}

// ─── RGB ↔ HSV ───────────────────────────────────────────────────────
// H armazenado como u8 0-255 (mapeia 0-360°), S e V como u8 0-255.

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);

    let cmax = rf.max(gf).max(bf);
    let cmin = rf.min(gf).min(bf);
    let delta = cmax - cmin;

    let h_deg = if delta < 1e-10 {
        0.0
    } else if (cmax - rf).abs() < 1e-10 {
        60.0 * (((gf - bf) / delta) % 6.0)
    } else if (cmax - gf).abs() < 1e-10 {
        60.0 * ((bf - rf) / delta + 2.0)
    } else {
        60.0 * ((rf - gf) / delta + 4.0)
    };
    let h_deg = if h_deg < 0.0 { h_deg + 360.0 } else { h_deg };

    let s = if cmax < 1e-10 { 0.0 } else { delta / cmax };
    let v = cmax;

    (
        (h_deg / 360.0 * 255.0).round().clamp(0.0, 255.0) as u8,
        (s * 255.0).round().clamp(0.0, 255.0) as u8,
        (v * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> (u8, u8, u8) {
    let hf = h as f64 / 255.0 * 360.0;
    let sf = s as f64 / 255.0;
    let vf = v as f64 / 255.0;

    let c = vf * sf;
    let h_prime = (hf / 60.0) % 6.0;
    let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
    let m = vf - c;

    let (r1, g1, b1) = if h_prime < 1.0 {
        (c, x, 0.0)
    } else if h_prime < 2.0 {
        (x, c, 0.0)
    } else if h_prime < 3.0 {
        (0.0, c, x)
    } else if h_prime < 4.0 {
        (0.0, x, c)
    } else if h_prime < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

// ─── RGB ↔ HSL ───────────────────────────────────────────────────────
// H armazenado como u8 0-255 (mapeia 0-360°), S e L como u8 0-255.

pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);

    let cmax = rf.max(gf).max(bf);
    let cmin = rf.min(gf).min(bf);
    let delta = cmax - cmin;
    let l = (cmax + cmin) / 2.0;

    let h_deg = if delta < 1e-10 {
        0.0
    } else if (cmax - rf).abs() < 1e-10 {
        60.0 * (((gf - bf) / delta) % 6.0)
    } else if (cmax - gf).abs() < 1e-10 {
        60.0 * ((bf - rf) / delta + 2.0)
    } else {
        60.0 * ((rf - gf) / delta + 4.0)
    };
    let h_deg = if h_deg < 0.0 { h_deg + 360.0 } else { h_deg };

    let s = if delta < 1e-10 {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };

    (
        (h_deg / 360.0 * 255.0).round().clamp(0.0, 255.0) as u8,
        (s * 255.0).round().clamp(0.0, 255.0) as u8,
        (l * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn hsl_to_rgb(h: u8, s: u8, l: u8) -> (u8, u8, u8) {
    let hf = h as f64 / 255.0 * 360.0;
    let sf = s as f64 / 255.0;
    let lf = l as f64 / 255.0;

    let c = (1.0 - (2.0 * lf - 1.0).abs()) * sf;
    let h_prime = (hf / 60.0) % 6.0;
    let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
    let m = lf - c / 2.0;

    let (r1, g1, b1) = if h_prime < 1.0 {
        (c, x, 0.0)
    } else if h_prime < 2.0 {
        (x, c, 0.0)
    } else if h_prime < 3.0 {
        (0.0, c, x)
    } else if h_prime < 4.0 {
        (0.0, x, c)
    } else if h_prime < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

// ─── RGB ↔ CMYK ─────────────────────────────────────────────────────
// C, M, Y, K armazenados como u8 0-255 (mapeia 0.0-1.0).

pub fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> (u8, u8, u8, u8) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);

    let k = 1.0 - rf.max(gf).max(bf);

    if k > 1.0 - 1e-10 {
        return (0, 0, 0, 255);
    }

    let c = (1.0 - rf - k) / (1.0 - k);
    let m = (1.0 - gf - k) / (1.0 - k);
    let y = (1.0 - bf - k) / (1.0 - k);

    (
        (c * 255.0).round().clamp(0.0, 255.0) as u8,
        (m * 255.0).round().clamp(0.0, 255.0) as u8,
        (y * 255.0).round().clamp(0.0, 255.0) as u8,
        (k * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn cmyk_to_rgb(c: u8, m: u8, y: u8, k: u8) -> (u8, u8, u8) {
    let (cf, mf, yf, kf) = (
        c as f64 / 255.0,
        m as f64 / 255.0,
        y as f64 / 255.0,
        k as f64 / 255.0,
    );

    let r = (255.0 * (1.0 - cf) * (1.0 - kf)).round().clamp(0.0, 255.0) as u8;
    let g = (255.0 * (1.0 - mf) * (1.0 - kf)).round().clamp(0.0, 255.0) as u8;
    let b = (255.0 * (1.0 - yf) * (1.0 - kf)).round().clamp(0.0, 255.0) as u8;

    (r, g, b)
}

// ─── Pipeline configurável ──────────────────────────────────────────

/// Aplica pipeline de conversão: para cada espaço, faz RGB→espaço→RGB.
pub fn apply_pipeline(fb: &mut Framebuffer, pipeline: &[ColorSpace]) {
    for py in 0..fb.height {
        for px in 0..fb.width {
            let [mut r, mut g, mut b, a] = fb.get_pixel(px, py);

            for &space in pipeline {
                let (r2, g2, b2) = convert_roundtrip(r, g, b, space);
                r = r2;
                g = g2;
                b = b2;
            }

            fb.set_pixel(px, py, [r, g, b, a]);
        }
    }
}

/// Aplica o ciclo fixo RGB → YCbCr → HSV → RGB (retrocompatível).
pub fn apply_cycle(fb: &mut Framebuffer) {
    apply_pipeline(fb, &[ColorSpace::YCbCr, ColorSpace::HSV]);
}

// ─── Imagem de teste ─────────────────────────────────────────────────

/// Gera imagem de teste com gradiente arco-íris.
/// Eixo X = matiz (0-360°), eixo Y = saturação/brilho decrescente.
pub fn generate_test_image(width: u32, height: u32) -> Framebuffer {
    let mut fb = Framebuffer::new(width, height);

    for py in 0..height {
        let t = py as f64 / height as f64;
        let sat = 1.0 - t * 0.4;
        let val = 1.0 - t * 0.5;

        for px in 0..width {
            let hue = (px as f64 / width as f64) * 360.0;

            let c = val * sat;
            let h_prime = hue / 60.0;
            let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
            let m = val - c;

            let (r1, g1, b1) = if h_prime < 1.0 {
                (c, x, 0.0)
            } else if h_prime < 2.0 {
                (x, c, 0.0)
            } else if h_prime < 3.0 {
                (0.0, c, x)
            } else if h_prime < 4.0 {
                (0.0, x, c)
            } else if h_prime < 5.0 {
                (x, 0.0, c)
            } else {
                (c, 0.0, x)
            };

            fb.set_pixel(px, py, [
                ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
                ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
                ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }

    fb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_to_ycbcr_black() {
        let (y, cb, cr) = rgb_to_ycbcr(0, 0, 0);
        assert_eq!(y, 0);
        assert_eq!(cb, 128);
        assert_eq!(cr, 128);
    }

    #[test]
    fn rgb_to_ycbcr_white() {
        let (y, cb, cr) = rgb_to_ycbcr(255, 255, 255);
        assert_eq!(y, 255);
        assert_eq!(cb, 128);
        assert_eq!(cr, 128);
    }

    #[test]
    fn ycbcr_roundtrip_near_identity() {
        let (y, cb, cr) = rgb_to_ycbcr(100, 150, 200);
        let (r, g, b) = ycbcr_to_rgb(y, cb, cr);
        assert!((r as i16 - 100).unsigned_abs() <= 2);
        assert!((g as i16 - 150).unsigned_abs() <= 2);
        assert!((b as i16 - 200).unsigned_abs() <= 2);
    }

    #[test]
    fn hsv_roundtrip_pure_red() {
        let (h, s, v) = rgb_to_hsv(255, 0, 0);
        let (r, g, b) = hsv_to_rgb(h, s, v);
        assert_eq!(r, 255);
        assert!(g <= 1);
        assert!(b <= 1);
    }

    #[test]
    fn hsv_roundtrip_pure_green() {
        let (h, s, v) = rgb_to_hsv(0, 255, 0);
        let (r, g, b) = hsv_to_rgb(h, s, v);
        assert!(r <= 2);
        assert_eq!(g, 255);
        assert!(b <= 2);
    }

    #[test]
    fn hsv_black_and_white() {
        let (h, s, v) = rgb_to_hsv(0, 0, 0);
        assert_eq!((h, s, v), (0, 0, 0));

        let (_h, s, v) = rgb_to_hsv(255, 255, 255);
        assert_eq!(s, 0);
        assert_eq!(v, 255);
    }

    #[test]
    fn hsl_roundtrip_pure_red() {
        let (h, s, l) = rgb_to_hsl(255, 0, 0);
        let (r, g, b) = hsl_to_rgb(h, s, l);
        assert!((r as i16 - 255).unsigned_abs() <= 1);
        assert!(g <= 2);
        assert!(b <= 2);
    }

    #[test]
    fn hsl_roundtrip_mid_gray() {
        let (h, s, l) = rgb_to_hsl(128, 128, 128);
        assert_eq!(s, 0);
        let (r, g, b) = hsl_to_rgb(h, s, l);
        assert!((r as i16 - 128).unsigned_abs() <= 1);
        assert!((g as i16 - 128).unsigned_abs() <= 1);
        assert!((b as i16 - 128).unsigned_abs() <= 1);
    }

    #[test]
    fn hsl_black_and_white() {
        let (_, _, l) = rgb_to_hsl(0, 0, 0);
        assert_eq!(l, 0);

        let (_, s, l) = rgb_to_hsl(255, 255, 255);
        assert_eq!(s, 0);
        assert_eq!(l, 255);
    }

    #[test]
    fn cmyk_roundtrip_pure_red() {
        let (c, m, y, k) = rgb_to_cmyk(255, 0, 0);
        assert_eq!(c, 0);
        assert_eq!(k, 0);
        let (r, g, b) = cmyk_to_rgb(c, m, y, k);
        assert_eq!(r, 255);
        assert_eq!(g, 0);
        assert_eq!(b, 0);
    }

    #[test]
    fn cmyk_black() {
        let (c, m, y, k) = rgb_to_cmyk(0, 0, 0);
        assert_eq!((c, m, y, k), (0, 0, 0, 255));
        let (r, g, b) = cmyk_to_rgb(c, m, y, k);
        assert_eq!((r, g, b), (0, 0, 0));
    }

    #[test]
    fn cmyk_roundtrip_arbitrary() {
        let (c, m, y, k) = rgb_to_cmyk(100, 150, 200);
        let (r, g, b) = cmyk_to_rgb(c, m, y, k);
        assert!((r as i16 - 100).unsigned_abs() <= 1);
        assert!((g as i16 - 150).unsigned_abs() <= 1);
        assert!((b as i16 - 200).unsigned_abs() <= 1);
    }

    #[test]
    fn colorspace_from_str() {
        assert_eq!(ColorSpace::from_str("ycbcr"), Some(ColorSpace::YCbCr));
        assert_eq!(ColorSpace::from_str("HSV"), Some(ColorSpace::HSV));
        assert_eq!(ColorSpace::from_str("hsl"), Some(ColorSpace::HSL));
        assert_eq!(ColorSpace::from_str("CMYK"), Some(ColorSpace::CMYK));
        assert_eq!(ColorSpace::from_str("nope"), None);
    }

    #[test]
    fn pipeline_matches_legacy_cycle() {
        let mut fb1 = generate_test_image(16, 16);
        let mut fb2 = generate_test_image(16, 16);

        apply_cycle(&mut fb1);
        apply_pipeline(&mut fb2, &[ColorSpace::YCbCr, ColorSpace::HSV]);

        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(fb1.get_pixel(x, y), fb2.get_pixel(x, y));
            }
        }
    }

    #[test]
    fn full_cycle_degrades_over_iterations() {
        let mut fb = generate_test_image(32, 32);
        let original: Vec<[u8; 4]> = (0..32).map(|x| fb.get_pixel(x, 8)).collect();

        for _ in 0..100 {
            apply_cycle(&mut fb);
        }

        let after: Vec<[u8; 4]> = (0..32).map(|x| fb.get_pixel(x, 8)).collect();

        let total_diff: u32 = original
            .iter()
            .zip(after.iter())
            .map(|(o, a)| {
                (o[0] as i32 - a[0] as i32).unsigned_abs()
                    + (o[1] as i32 - a[1] as i32).unsigned_abs()
                    + (o[2] as i32 - a[2] as i32).unsigned_abs()
            })
            .sum();

        assert!(total_diff > 0, "Expected color degradation after 100 cycles");
    }

    #[test]
    fn generate_test_image_dimensions() {
        let fb = generate_test_image(64, 32);
        assert_eq!(fb.width, 64);
        assert_eq!(fb.height, 32);
        let [_, _, _, a] = fb.get_pixel(0, 0);
        assert_eq!(a, 255);
    }
}

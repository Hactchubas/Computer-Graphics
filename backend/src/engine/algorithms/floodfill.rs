use crate::engine::framebuffer::Framebuffer;

/// Lê o pixel se (x, y) está dentro dos limites do framebuffer.
fn pixel_at(fb: &Framebuffer, x: i32, y: i32) -> Option<[u8; 4]> {
    if x < 0 || y < 0 {
        return None;
    }
    let (ux, uy) = (x as u32, y as u32);
    if ux >= fb.width || uy >= fb.height {
        return None;
    }
    Some(fb.get_pixel(ux, uy))
}

/// Flood fill recursivo com 4-conectividade.
pub fn flood_fill_recursive(fb: &mut Framebuffer, x: i32, y: i32, new_color: [u8; 4]) {
    let Some(target) = pixel_at(fb, x, y) else { return };
    if target == new_color {
        return;
    }
    fill_recursive(fb, x, y, target, new_color);
}

fn fill_recursive(fb: &mut Framebuffer, x: i32, y: i32, target: [u8; 4], new_color: [u8; 4]) {
    if pixel_at(fb, x, y) != Some(target) {
        return;
    }
    fb.set_pixel(x as u32, y as u32, new_color);
    fill_recursive(fb, x + 1, y, target, new_color);
    fill_recursive(fb, x - 1, y, target, new_color);
    fill_recursive(fb, x, y + 1, target, new_color);
    fill_recursive(fb, x, y - 1, target, new_color);
}

/// Flood fill iterativo com 4-conectividade, usando pilha explícita.
pub fn flood_fill_iterative(fb: &mut Framebuffer, x: i32, y: i32, new_color: [u8; 4]) {
    let Some(target) = pixel_at(fb, x, y) else { return };
    if target == new_color {
        return;
    }
    let mut stack: Vec<(i32, i32)> = vec![(x, y)];
    while let Some((cx, cy)) = stack.pop() {
        if pixel_at(fb, cx, cy) != Some(target) {
            continue;
        }
        fb.set_pixel(cx as u32, cy as u32, new_color);
        stack.push((cx + 1, cy));
        stack.push((cx - 1, cy));
        stack.push((cx, cy + 1));
        stack.push((cx, cy - 1));
    }
}

// ─── Testes ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const BG: [u8; 4] = [0, 0, 0, 255];      // fundo
    const BORDER: [u8; 4] = [255, 0, 0, 255]; // borda vermelha
    const FILL: [u8; 4] = [0, 200, 0, 255];   // verde, cor de preenchimento

    /// Canvas com uma borda retangular vermelha de 8x6 em (1..=8, 1..=6),
    /// interior preto. Útil para testar preenchimento contido.
    fn canvas_with_rect_border() -> Framebuffer {
        let mut fb = Framebuffer::new(12, 10);
        fb.clear_with(BG);
        // borda horizontal (topo e base)
        for x in 1..=8 {
            fb.set_pixel(x, 1, BORDER);
            fb.set_pixel(x, 6, BORDER);
        }
        // borda vertical (esquerda e direita)
        for y in 1..=6 {
            fb.set_pixel(1, y, BORDER);
            fb.set_pixel(8, y, BORDER);
        }
        fb
    }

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

    // ── flood_fill_recursive ────────────────────────────────────────

    #[test]
    fn recursive_fills_interior_only() {
        let mut fb = canvas_with_rect_border();
        // semente dentro do retângulo
        flood_fill_recursive(&mut fb, 4, 3, FILL);
        // interior: (2..=7) × (2..=5) = 6 × 4 = 24 pixels
        assert_eq!(count_color(&fb, FILL), 24, "número de pixels preenchidos");
        // bordas intactas
        assert_eq!(fb.get_pixel(1, 1), BORDER);
        assert_eq!(fb.get_pixel(8, 6), BORDER);
        // fora do retângulo continua BG
        assert_eq!(fb.get_pixel(0, 0), BG);
        assert_eq!(fb.get_pixel(10, 8), BG);
    }

    #[test]
    fn recursive_seed_on_border_fills_border_color_region() {
        // Se o usuário clica numa borda vermelha, o flood fill substitui a
        // borda (todo o "anel" vermelho) — comportamento correto: a "região"
        // é o conjunto conectado da cor do ponto clicado.
        let mut fb = canvas_with_rect_border();
        flood_fill_recursive(&mut fb, 1, 1, FILL);
        // a borda inteira (24 pixels do anel) virou FILL
        // perímetro: 8*2 + 6*2 - 4 = 24
        assert_eq!(count_color(&fb, FILL), 24);
        // interior continua BG (não vazou)
        assert_eq!(fb.get_pixel(4, 3), BG);
    }

    #[test]
    fn recursive_noop_when_already_target_color() {
        let mut fb = Framebuffer::new(5, 5);
        fb.clear_with(FILL);
        // semente já é FILL; deve ser no-op (e não pode loopar infinitamente)
        flood_fill_recursive(&mut fb, 2, 2, FILL);
        assert_eq!(count_color(&fb, FILL), 25);
    }

    #[test]
    fn recursive_does_not_leak_through_diagonal() {
        // 4-conectividade: pixels só conectados pela diagonal NÃO compartilham região.
        // Tabuleiro xadrez minúsculo:
        //   B F
        //   F B
        // semente em (0,0) só preenche (0,0); não vai pra (1,1).
        let mut fb = Framebuffer::new(2, 2);
        fb.set_pixel(0, 0, BG);
        fb.set_pixel(1, 0, BORDER);
        fb.set_pixel(0, 1, BORDER);
        fb.set_pixel(1, 1, BG);
        flood_fill_recursive(&mut fb, 0, 0, FILL);
        assert_eq!(fb.get_pixel(0, 0), FILL);
        assert_eq!(fb.get_pixel(1, 1), BG, "diagonal não conecta em 4-conectividade");
    }

    #[test]
    fn recursive_out_of_bounds_seed_is_safe() {
        let mut fb = Framebuffer::new(5, 5);
        fb.clear_with(BG);
        flood_fill_recursive(&mut fb, -1, 0, FILL);
        flood_fill_recursive(&mut fb, 0, -1, FILL);
        flood_fill_recursive(&mut fb, 5, 0, FILL);
        flood_fill_recursive(&mut fb, 0, 5, FILL);
        // ninguém mudou
        assert_eq!(count_color(&fb, FILL), 0);
    }

    // ── flood_fill_iterative ────────────────────────────────────────

    #[test]
    fn iterative_fills_interior_only() {
        let mut fb = canvas_with_rect_border();
        flood_fill_iterative(&mut fb, 4, 3, FILL);
        assert_eq!(count_color(&fb, FILL), 24);
        assert_eq!(fb.get_pixel(1, 1), BORDER);
        assert_eq!(fb.get_pixel(0, 0), BG);
    }

    #[test]
    fn iterative_matches_recursive() {
        // ambos devem produzir o mesmo resultado em qualquer cenário
        let mut fb_r = canvas_with_rect_border();
        let mut fb_i = canvas_with_rect_border();
        flood_fill_recursive(&mut fb_r, 4, 3, FILL);
        flood_fill_iterative(&mut fb_i, 4, 3, FILL);
        for y in 0..fb_r.height {
            for x in 0..fb_r.width {
                assert_eq!(
                    fb_r.get_pixel(x, y),
                    fb_i.get_pixel(x, y),
                    "divergência em ({},{})",
                    x,
                    y
                );
            }
        }
    }

    #[test]
    fn iterative_noop_when_already_target_color() {
        let mut fb = Framebuffer::new(5, 5);
        fb.clear_with(FILL);
        flood_fill_iterative(&mut fb, 2, 2, FILL);
        assert_eq!(count_color(&fb, FILL), 25);
    }

    #[test]
    fn iterative_does_not_leak_through_diagonal() {
        let mut fb = Framebuffer::new(2, 2);
        fb.set_pixel(0, 0, BG);
        fb.set_pixel(1, 0, BORDER);
        fb.set_pixel(0, 1, BORDER);
        fb.set_pixel(1, 1, BG);
        flood_fill_iterative(&mut fb, 0, 0, FILL);
        assert_eq!(fb.get_pixel(0, 0), FILL);
        assert_eq!(fb.get_pixel(1, 1), BG);
    }

    #[test]
    fn iterative_handles_large_open_area() {
        // canvas 50x50 inteiro vazio — pilha cresce, mas não estoura.
        let mut fb = Framebuffer::new(50, 50);
        fb.clear_with(BG);
        flood_fill_iterative(&mut fb, 25, 25, FILL);
        assert_eq!(count_color(&fb, FILL), 50 * 50);
    }

    #[test]
    fn helper_pixel_at_respects_bounds() {
        let fb = canvas_with_rect_border();
        assert_eq!(pixel_at(&fb, -1, 0), None);
        assert_eq!(pixel_at(&fb, 0, -1), None);
        assert_eq!(pixel_at(&fb, 12, 0), None);
        assert_eq!(pixel_at(&fb, 0, 10), None);
        assert_eq!(pixel_at(&fb, 0, 0), Some(BG));
    }
}

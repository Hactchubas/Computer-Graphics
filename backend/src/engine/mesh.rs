use serde::Serialize;

/// Mesh enviada ao frontend como JSON. Vértices têm posição + cor; índices
/// definem 12 triângulos (6 faces × 2).
#[derive(Serialize)]
pub struct CubeMesh {
    pub positions: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 3]>,
    pub indices: Vec<u16>,
}

/// Cubo unitário centrado na origem, 24 vértices (4 por face) e 36 índices.
pub fn cube_colored() -> CubeMesh {
    const S: f32 = 0.5;

    // Cores no padrão do cubo mágico (Western/BOY): opostos W↔Y, R↔O, B↔G.
    let faces: [([[f32; 3]; 4], [f32; 3]); 6] = [
        // +X (direita) — azul
        ([[ S, -S,  S], [ S, -S, -S], [ S,  S, -S], [ S,  S,  S]], [0.00, 0.27, 0.68]),
        // -X (esquerda) — verde
        ([[-S, -S, -S], [-S, -S,  S], [-S,  S,  S], [-S,  S, -S]], [0.00, 0.61, 0.28]),
        // +Y (topo) — branco
        ([[-S,  S,  S], [ S,  S,  S], [ S,  S, -S], [-S,  S, -S]], [0.95, 0.95, 0.95]),
        // -Y (base) — amarelo
        ([[-S, -S, -S], [ S, -S, -S], [ S, -S,  S], [-S, -S,  S]], [1.00, 0.85, 0.00]),
        // +Z (frente) — vermelho
        ([[-S, -S,  S], [ S, -S,  S], [ S,  S,  S], [-S,  S,  S]], [0.85, 0.13, 0.13]),
        // -Z (trás) — laranja
        ([[ S, -S, -S], [-S, -S, -S], [-S,  S, -S], [ S,  S, -S]], [1.00, 0.45, 0.00]),
    ];

    let mut positions = Vec::with_capacity(24);
    let mut colors = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    for (face_idx, (verts, color)) in faces.iter().enumerate() {
        let base = (face_idx * 4) as u16;
        for v in verts {
            positions.push(*v);
            colors.push(*color);
        }
        // Dois triângulos do quad: (0,1,2) e (0,2,3) — preserva o CCW.
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    CubeMesh { positions, colors, indices }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_expected_counts() {
        let m = cube_colored();
        assert_eq!(m.positions.len(), 24);
        assert_eq!(m.colors.len(), 24);
        assert_eq!(m.indices.len(), 36);
    }

    #[test]
    fn indices_are_in_range() {
        let m = cube_colored();
        for &i in &m.indices {
            assert!((i as usize) < m.positions.len(), "índice {} fora do range", i);
        }
    }

    #[test]
    fn each_face_has_uniform_color() {
        // 6 faces × 4 vértices cada. Os 4 vértices de uma face devem
        // compartilhar a mesma cor.
        let m = cube_colored();
        for face in 0..6 {
            let base = face * 4;
            let c0 = m.colors[base];
            for k in 1..4 {
                assert_eq!(
                    m.colors[base + k], c0,
                    "face {} tem cor diferente no vértice {}", face, k
                );
            }
        }
    }

    #[test]
    fn faces_have_distinct_colors() {
        let m = cube_colored();
        let face_colors: Vec<[f32; 3]> = (0..6).map(|f| m.colors[f * 4]).collect();
        for i in 0..6 {
            for j in (i + 1)..6 {
                assert_ne!(
                    face_colors[i], face_colors[j],
                    "faces {} e {} têm a mesma cor", i, j
                );
            }
        }
    }

    #[test]
    fn positions_form_unit_cube() {
        let m = cube_colored();
        for p in &m.positions {
            for &c in p {
                assert!(
                    (c.abs() - 0.5).abs() < 1e-5,
                    "coordenada {} não é ±0.5", c
                );
            }
        }
    }
}

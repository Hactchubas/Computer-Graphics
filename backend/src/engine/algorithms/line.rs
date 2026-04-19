/// Algoritmo recursivo de subdivisão por ponto médio.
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

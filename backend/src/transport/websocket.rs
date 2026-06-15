use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;

use crate::engine::algorithms::{circle, color, ellipse, floodfill, line, rectangle, scan_line};
use crate::engine::framebuffer::Framebuffer;
use crate::engine::scene::Frame;
use crate::transport::protocol;

pub async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

/// Estado por conexão — cada cena pode manter dados entre mensagens.
#[derive(Default)]
struct State {
    color_image: Option<Framebuffer>,
    canvas: Option<Framebuffer>,
    bg: [u8; 4],
}

async fn handle_socket(mut socket: WebSocket) {
    tracing::info!("WebSocket client connected");
    let mut state = State::default();

    while let Some(Ok(msg)) = socket.recv().await {
        let Message::Text(text) = msg else { continue };
        let Some(json) = process_message(&text, &mut state) else { continue };
        if socket.send(Message::Text(json.into())).await.is_err() {
            break;
        }
    }

    tracing::info!("WebSocket client disconnected");
}

fn process_message(text: &str, state: &mut State) -> Option<String> {
    let input = protocol::parse_input(text).ok()?;

    let frame = match input.action.as_str() {
        "draw_line" => handle_draw_line_legacy(&input.params),
        "color_init" => handle_color_init(&input.params, state),
        "color_step" => handle_color_step(&input.params, state)?,

        // Protocolo stateful
        "canvas_init" => handle_canvas_init(&input.params, state),
        "canvas_clear" => handle_canvas_clear(&input.params, state)?,
        "canvas_refresh" => handle_canvas_refresh(state)?,
        "canvas_draw_line" => handle_canvas_draw_line(&input.params, state)?,
        "canvas_draw_rectangle" => handle_canvas_draw_rectangle(&input.params, state)?,
        "canvas_draw_circle" => handle_canvas_draw_circle(&input.params, state)?,
        "canvas_draw_ellipse" => handle_canvas_draw_ellipse(&input.params, state)?,
        "canvas_flood_fill" => handle_canvas_flood_fill(&input.params, state)?,
        "canvas_scan_line" => handle_canvas_scan_line(&input.params, state)?,
        "canvas_draw_polygon" => handle_canvas_draw_polygon(&input.params, state)?,

        _ => {
            tracing::warn!("Unknown action: {}", input.action);
            return None;
        }
    };

    Some(protocol::frame_to_json(&frame))
}

// ─── Linha da atividade 1 (midpoint) ─────────────────────────

fn handle_draw_line_legacy(params: &serde_json::Value) -> Frame {
    let x0 = params["x0"].as_f64().unwrap_or(0.0);
    let y0 = params["y0"].as_f64().unwrap_or(0.0);
    let x1 = params["x1"].as_f64().unwrap_or(0.0);
    let y1 = params["y1"].as_f64().unwrap_or(0.0);
    let grid_w = params["grid_w"].as_u64().unwrap_or(30) as u32;
    let grid_h = params["grid_h"].as_u64().unwrap_or(30) as u32;

    let bg = [18, 18, 28, 255];
    let line_color = [140, 140, 160, 255];
    let endpoint_color = [255, 100, 100, 255];

    let mut fb = Framebuffer::new(grid_w, grid_h);
    fb.clear_with(bg);

    let mut pixels = Vec::new();
    line::midpoint_recursive(x0, y0, x1, y1, &mut pixels);

    for &(px, py) in &pixels {
        if px >= 0 && py >= 0 {
            fb.set_pixel(px as u32, py as u32, line_color);
        }
    }

    if x0 >= 0.0 && y0 >= 0.0 {
        fb.set_pixel(x0.round() as u32, y0.round() as u32, endpoint_color);
    }
    if x1 >= 0.0 && y1 >= 0.0 {
        fb.set_pixel(x1.round() as u32, y1.round() as u32, endpoint_color);
    }

    Frame::Image {
        data: fb.to_base64(),
        width: grid_w,
        height: grid_h,
    }
}

// ─── Color cycle scene ──────────────────────────────────────────────

fn handle_color_init(params: &serde_json::Value, state: &mut State) -> Frame {
    let w = params["width"].as_u64().unwrap_or(150) as u32;
    let h = params["height"].as_u64().unwrap_or(150) as u32;

    let fb = color::generate_test_image(w, h);
    let frame = Frame::Image {
        data: fb.to_base64(),
        width: fb.width,
        height: fb.height,
    };
    state.color_image = Some(fb);
    frame
}

fn handle_color_step(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let fb = state.color_image.as_mut()?;

    let pipeline: Vec<color::ColorSpace> = params
        .get("pipeline")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|s| s.as_str().and_then(color::ColorSpace::from_str))
                .collect()
        })
        .unwrap_or_else(|| vec![color::ColorSpace::YCbCr, color::ColorSpace::HSV]);

    color::apply_pipeline(fb, &pipeline);
    Some(Frame::Image {
        data: fb.to_base64(),
        width: fb.width,
        height: fb.height,
    })
}

// ─── Canvas stateful ───────────────────────────────────

fn parse_color(v: &serde_json::Value) -> [u8; 4] {
    v.as_array()
        .map(|arr| {
            let r = arr.first().and_then(|x| x.as_u64()).unwrap_or(0) as u8;
            let g = arr.get(1).and_then(|x| x.as_u64()).unwrap_or(0) as u8;
            let b = arr.get(2).and_then(|x| x.as_u64()).unwrap_or(0) as u8;
            let a = arr.get(3).and_then(|x| x.as_u64()).unwrap_or(255) as u8;
            [r, g, b, a]
        })
        .unwrap_or([255, 255, 255, 255])
}

fn current_frame(fb: &Framebuffer) -> Frame {
    Frame::Image {
        data: fb.to_base64(),
        width: fb.width,
        height: fb.height,
    }
}

fn handle_canvas_init(params: &serde_json::Value, state: &mut State) -> Frame {
    let w = params["width"].as_u64().unwrap_or(100).max(1) as u32;
    let h = params["height"].as_u64().unwrap_or(100).max(1) as u32;
    let bg = parse_color(&params["bg"]);

    let mut fb = Framebuffer::new(w, h);
    fb.clear_with(bg);

    let frame = current_frame(&fb);
    state.canvas = Some(fb);
    state.bg = bg;
    frame
}

fn handle_canvas_clear(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let color = params
        .get("color")
        .map(parse_color)
        .unwrap_or(state.bg);
    let fb = state.canvas.as_mut()?;
    fb.clear_with(color);
    state.bg = color;
    Some(current_frame(fb))
}

fn handle_canvas_refresh(state: &State) -> Option<Frame> {
    let fb = state.canvas.as_ref()?;
    Some(current_frame(fb))
}

/// Aplica `draw` no canvas. Se `preview` é true, clona antes (sem persistir
/// a modificação), permitindo overlay temporário enquanto o usuário arrasta.
fn draw_on_canvas<F>(state: &mut State, preview: bool, draw: F) -> Option<Frame>
where
    F: FnOnce(&mut Framebuffer),
{
    if preview {
        let mut fb = state.canvas.as_ref()?.clone();
        draw(&mut fb);
        Some(current_frame(&fb))
    } else {
        let fb = state.canvas.as_mut()?;
        draw(fb);
        Some(current_frame(fb))
    }
}

fn handle_canvas_draw_line(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let algorithm = params["algorithm"].as_str().unwrap_or("bresenham").to_string();
    let x0 = params["x0"].as_i64().unwrap_or(0) as i32;
    let y0 = params["y0"].as_i64().unwrap_or(0) as i32;
    let x1 = params["x1"].as_i64().unwrap_or(0) as i32;
    let y1 = params["y1"].as_i64().unwrap_or(0) as i32;
    let color = parse_color(&params["color"]);
    let preview = params["preview"].as_bool().unwrap_or(false);

    draw_on_canvas(state, preview, |fb| match algorithm.as_str() {
        "horizontal" => line::draw_horizontal(fb, x0, x1, y0, color),
        "vertical" => line::draw_vertical(fb, x0, y0, y1, color),
        "dda" => line::draw_dda(fb, x0 as f64, y0 as f64, x1 as f64, y1 as f64, color),
        _ => line::draw_bresenham(fb, x0, y0, x1, y1, color),
    })
}

fn handle_canvas_draw_rectangle(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let mode = params["mode"].as_str().unwrap_or("outline").to_string();
    let x0 = params["x0"].as_i64().unwrap_or(0) as i32;
    let y0 = params["y0"].as_i64().unwrap_or(0) as i32;
    let x1 = params["x1"].as_i64().unwrap_or(0) as i32;
    let y1 = params["y1"].as_i64().unwrap_or(0) as i32;
    let color = parse_color(&params["color"]);
    let preview = params["preview"].as_bool().unwrap_or(false);

    draw_on_canvas(state, preview, |fb| match mode.as_str() {
        "filled" => rectangle::filled(fb, x0, y0, x1, y1, color),
        _ => rectangle::outline(fb, x0, y0, x1, y1, color),
    })
}

fn handle_canvas_draw_circle(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let algorithm = params["algorithm"].as_str().unwrap_or("bresenham").to_string();
    let cx = params["cx"].as_i64().unwrap_or(0) as i32;
    let cy = params["cy"].as_i64().unwrap_or(0) as i32;
    let r = params["r"].as_i64().unwrap_or(0) as i32;
    let color = parse_color(&params["color"]);
    let preview = params["preview"].as_bool().unwrap_or(false);

    draw_on_canvas(state, preview, |fb| match algorithm.as_str() {
        "angular" => circle::circle_angular(fb, cx, cy, r, color),
        _ => circle::circle_bresenham(fb, cx, cy, r, color),
    })
}

fn handle_canvas_draw_ellipse(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let algorithm = params["algorithm"].as_str().unwrap_or("bresenham").to_string();
    let cx = params["cx"].as_i64().unwrap_or(0) as i32;
    let cy = params["cy"].as_i64().unwrap_or(0) as i32;
    let rx = params["rx"].as_i64().unwrap_or(0) as i32;
    let ry = params["ry"].as_i64().unwrap_or(0) as i32;
    let color = parse_color(&params["color"]);
    let preview = params["preview"].as_bool().unwrap_or(false);

    draw_on_canvas(state, preview, |fb| match algorithm.as_str() {
        "general" => ellipse::ellipse_general(fb, cx, cy, rx, ry, color),
        _ => ellipse::ellipse_bresenham(fb, cx, cy, rx, ry, color),
    })
}

// ─── Portfólio B: Flood Fill & Scan Line ─────────────────────────────

fn parse_vertices(v: &serde_json::Value) -> Vec<(i32, i32)> {
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    let pair = p.as_array()?;
                    let x = pair.first()?.as_i64()? as i32;
                    let y = pair.get(1)?.as_i64()? as i32;
                    Some((x, y))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn handle_canvas_flood_fill(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let algorithm = params["algorithm"].as_str().unwrap_or("iterative").to_string();
    let x = params["x"].as_i64().unwrap_or(0) as i32;
    let y = params["y"].as_i64().unwrap_or(0) as i32;
    let color = parse_color(&params["color"]);
    let preview = params["preview"].as_bool().unwrap_or(false);

    draw_on_canvas(state, preview, |fb| match algorithm.as_str() {
        "recursive" => floodfill::flood_fill_recursive(fb, x, y, color),
        _ => floodfill::flood_fill_iterative(fb, x, y, color),
    })
}

fn handle_canvas_scan_line(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let vertices = parse_vertices(&params["vertices"]);
    let color = parse_color(&params["color"]);
    let preview = params["preview"].as_bool().unwrap_or(false);

    draw_on_canvas(state, preview, |fb| {
        scan_line::scan_line(fb, &vertices, color);
    })
}

/// Desenha apenas as arestas do polígono (sem preenchimento) usando
/// Bresenham. Usado pelo frontend pra mostrar o polígono em construção.
fn handle_canvas_draw_polygon(params: &serde_json::Value, state: &mut State) -> Option<Frame> {
    let vertices = parse_vertices(&params["vertices"]);
    let color = parse_color(&params["color"]);
    let close = params["close"].as_bool().unwrap_or(false);
    let preview = params["preview"].as_bool().unwrap_or(true);

    draw_on_canvas(state, preview, |fb| {
        if vertices.len() < 2 {
            return;
        }
        for win in vertices.windows(2) {
            let (x0, y0) = win[0];
            let (x1, y1) = win[1];
            line::draw_bresenham(fb, x0, y0, x1, y1, color);
        }
        if close && vertices.len() >= 3 {
            let (x0, y0) = *vertices.last().unwrap();
            let (x1, y1) = vertices[0];
            line::draw_bresenham(fb, x0, y0, x1, y1, color);
        }
    })
}

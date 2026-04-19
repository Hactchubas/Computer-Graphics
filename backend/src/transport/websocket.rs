use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;

use crate::engine::algorithms::{color, line};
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
}

async fn handle_socket(mut socket: WebSocket) {
    tracing::info!("WebSocket client connected");
    let mut state = State::default();

    while let Some(Ok(msg)) = socket.recv().await {
        if let Message::Text(text) = msg {
            if let Some(json) = process_message(&text, &mut state) {
                if socket.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    }

    tracing::info!("WebSocket client disconnected");
}

fn process_message(text: &str, state: &mut State) -> Option<String> {
    let input = protocol::parse_input(text).ok()?;

    let frame = match input.action.as_str() {
        "draw_line" => handle_draw_line(&input.params),
        "color_init" => handle_color_init(&input.params, state),
        "color_step" => handle_color_step(&input.params, state)?,
        _ => {
            tracing::warn!("Unknown action: {}", input.action);
            return None;
        }
    };

    Some(protocol::frame_to_json(&frame))
}

// ─── Line scene ──────────────────────────────────────────────────────

fn handle_draw_line(params: &serde_json::Value) -> Frame {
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

    for y in 0..grid_h {
        for x in 0..grid_w {
            fb.set_pixel(x, y, bg);
        }
    }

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

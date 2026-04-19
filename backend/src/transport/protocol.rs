use crate::engine::scene::{Frame, Input};
use serde_json::{json, Value};

/// Deserializa mensagem JSON do frontend em Input.
pub fn parse_input(text: &str) -> Result<Input, serde_json::Error> {
    serde_json::from_str(text)
}

/// Serializa um Frame no formato wire do protocolo.
pub fn frame_to_json(frame: &Frame) -> String {
    let value: Value = match frame {
        Frame::Points { points, color } => {
            let pts: Vec<Value> = points.iter().map(|(x, y)| json!([x, y])).collect();
            json!({
                "type": "frame",
                "mode": "points",
                "data": {
                    "points": pts,
                    "color": color,
                }
            })
        }
        Frame::Image {
            data,
            width,
            height,
        } => {
            json!({
                "type": "frame",
                "mode": "image",
                "width": width,
                "height": height,
                "data": data,
            })
        }
        Frame::Params(v) => {
            json!({
                "type": "frame",
                "mode": "params",
                "data": v,
            })
        }
    };
    value.to_string()
}

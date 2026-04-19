use serde::{Deserialize, Serialize};

/// Representa a saída de uma cena para o frontend.
#[derive(Debug, Serialize)]
pub enum Frame {
    /// Lista de pontos com cor RGBA — frontend plota como pixels.
    Points {
        points: Vec<(u32, u32)>,
        color: [u8; 4],
    },
    /// Framebuffer RGBA completo codificado em base64.
    Image {
        data: String,
        width: u32,
        height: u32,
    },
    /// Parâmetros livres para shaders/cenas WebGL.
    Params(serde_json::Value),
}

/// Entrada recebida do frontend via WebSocket.
#[derive(Debug, Deserialize)]
pub struct Input {
    pub action: String,
    #[serde(default)]
    pub params: serde_json::Value,
}

/// Trait que cada cena/demo deve implementar.
/// O aluno cria structs que implementam Scene para cada tópico da disciplina.
pub trait Scene: Send {
    fn name(&self) -> &str;
    fn update(&mut self, input: &Input) -> Frame;
}

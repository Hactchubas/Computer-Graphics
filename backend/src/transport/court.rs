//! WebSocket handler para a quadra de basquete multiplayer
//! Estado global em `Arc<Mutex<CourtState>>`. Loop de simulação roda em task
//! Tokio dedicada (~60Hz) e broadcasta o estado pra todos os clientes a
//! ~20Hz via `tokio::sync::broadcast::Sender<String>`.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use axum::Json;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, Mutex};

use crate::engine::physics::{Ball, StaticAabb, StaticSphere, Vec3, World};

const SIM_DT: f32 = 1.0 / 60.0;
const BROADCAST_EVERY_N_TICKS: u32 = 3; // 60Hz / 3 = 20Hz

/// Manifest de texturas por superfície. URLs None → o frontend usa o
/// fallback procedural. Repeat_* controla o tile.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct TextureSet {
    pub diffuse:   Option<&'static str>,
    pub normal:    Option<&'static str>,
    pub roughness: Option<&'static str>,
    pub ao:        Option<&'static str>,
    pub repeat_x: f32,
    pub repeat_y: f32,
}

impl TextureSet {
    pub const NONE: Self = Self {
        diffuse: None, normal: None, roughness: None, ao: None,
        repeat_x: 1.0, repeat_y: 1.0,
    };
}

/// Fonte da verdade das dimensões da quadra e parâmetros de gameplay.
/// Servida via `GET /api/court/config`; frontend consome antes de montar a cena.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct CourtConfig {
    // Geometria da quadra
    pub width: f32,
    pub length: f32,
    pub fence_height: f32,
    // Aro + tabela
    pub hoop_x: f32,
    pub hoop_y: f32,
    pub hoop_z: f32,
    pub rim_radius: f32,
    pub backboard_offset: f32,
    pub board_width: f32,
    pub board_height: f32,
    pub board_thickness: f32,
    pub board_y_offset: f32,   // centro da tabela = hoop_y + board_y_offset
    // Bola
    pub ball_radius: f32,
    // Gameplay
    pub pickup_range: f32,
    pub max_shoot_speed: f32,
    pub shoot_charge_ms: f32,
    pub hand_forward: f32,
    pub hand_drop: f32,
    // Player
    pub eye_height: f32,
    // Texturas por superfície
    pub floor_tex: TextureSet,
    pub grass_tex: TextureSet,
    pub ball_tex:  TextureSet,
    pub board_tex: TextureSet,
}

impl CourtConfig {
    pub const DEFAULT: Self = Self {
        width: 15.0,
        length: 10.0,
        fence_height: 3.5,
        hoop_x: 0.0,
        hoop_y: 3.05,
        hoop_z: 4.0,
        rim_radius: 0.425,
        backboard_offset: 0.35,
        board_width: 1.8,
        board_height: 1.05,
        board_thickness: 0.05,
        board_y_offset: 0.3,
        ball_radius: 0.12,
        pickup_range: 1.8,
        max_shoot_speed: 18.0,
        shoot_charge_ms: 1500.0,
        hand_forward: 0.55,
        hand_drop: 0.30,
        eye_height: 1.7,
        floor_tex: TextureSet {
            diffuse:   Some("/textures/WoodFloor007_1K-JPG/WoodFloor007_1K-JPG_Color.jpg"),
            normal:    Some("/textures/WoodFloor007_1K-JPG/WoodFloor007_1K-JPG_NormalGL.jpg"),
            roughness: Some("/textures/WoodFloor007_1K-JPG/WoodFloor007_1K-JPG_Roughness.jpg"),
            ao:        Some("/textures/WoodFloor007_1K-JPG/WoodFloor007_1K-JPG_AmbientOcclusion.jpg"),
            repeat_x: 4.0,
            repeat_y: 3.0,
        },
        grass_tex: TextureSet {
            diffuse:   Some("/textures/Ground037_1K-JPG/Ground037_1K-JPG_Color.jpg"),
            normal:    Some("/textures/Ground037_1K-JPG/Ground037_1K-JPG_NormalGL.jpg"),
            roughness: Some("/textures/Ground037_1K-JPG/Ground037_1K-JPG_Roughness.jpg"),
            ao:        Some("/textures/Ground037_1K-JPG/Ground037_1K-JPG_AmbientOcclusion.jpg"),
            repeat_x: 24.0,
            repeat_y: 24.0,
        },
        ball_tex: TextureSet {
            diffuse: Some("/textures/balldimpled.png"),
            ..TextureSet::NONE
        },
        board_tex: TextureSet::NONE,
    };
}

pub async fn get_config() -> Json<CourtConfig> {
    Json(CourtConfig::DEFAULT)
}

#[derive(Clone, Debug, Serialize)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub color: String,
    pub pos: Vec3,
    pub look: Vec3,
}

pub struct CourtState {
    pub players: HashMap<String, Player>,
    pub world: World,
    pub config: CourtConfig,
}

impl CourtState {
    pub fn new(config: CourtConfig) -> Self {
        let mut world = World::new();
        world.court_half_width = config.width / 2.0;
        world.court_half_length = config.length / 2.0;

        // Spawn 6 bolas em fileira no meio da quadra.
        for i in 0..6 {
            let x = -2.5 + i as f32;
            let pos = Vec3::new(x, 20.5, 0.0);
            world.balls.push(Ball {
                id: i,
                pos,
                vel: Vec3::ZERO,
                radius: config.ball_radius,
                held_by: None,
                spawn: pos,
            });
        }

        // Anel do aro: 16 esferinhas distribuídas em círculo em torno do aro.
        let n = 16;
        for i in 0..n {
            let angle = i as f32 * std::f32::consts::TAU / n as f32;
            world.static_spheres.push(StaticSphere {
                pos: Vec3::new(
                    config.hoop_x + config.rim_radius * angle.cos(),
                    config.hoop_y,
                    config.hoop_z + config.rim_radius * angle.sin(),
                ),
                radius: 0.025,
            });
        }

        // Tabela do aro: AABB centrado atrás do aro (offset em +Z e em +Y).
        let bx = config.hoop_x;
        let by = config.hoop_y + config.board_y_offset;
        let bz = config.hoop_z + config.backboard_offset;
        let hw = config.board_width / 2.0;
        let hh = config.board_height / 2.0;
        let hd = config.board_thickness / 2.0;
        world.static_aabbs.push(StaticAabb {
            min: Vec3::new(bx - hw, by - hh, bz - hd),
            max: Vec3::new(bx + hw, by + hh, bz + hd),
        });

        Self {
            players: HashMap::new(),
            world,
            config,
        }
    }
}

pub type SharedCourt = Arc<Mutex<CourtState>>;

#[derive(Clone)]
pub struct CourtApp {
    pub state: SharedCourt,
    pub tx: broadcast::Sender<String>,
    pub next_player_id: Arc<AtomicU32>,
}

impl CourtApp {
    pub fn new(config: CourtConfig) -> Self {
        let (tx, _) = broadcast::channel(64);
        let app = Self {
            state: Arc::new(Mutex::new(CourtState::new(config))),
            tx,
            next_player_id: Arc::new(AtomicU32::new(1)),
        };
        app.spawn_simulation_loop();
        app
    }

    fn next_id(&self) -> String {
        let n = self.next_player_id.fetch_add(1, Ordering::Relaxed);
        format!("p{n}")
    }

    fn spawn_simulation_loop(&self) {
        let state = self.state.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(16));
            let mut tick: u32 = 0;
            loop {
                interval.tick().await;
                let mut s = state.lock().await;
                let cfg = s.config;

                // Bolas seguradas: posição = mão do player
                let CourtState { players, world, .. } = &mut *s;
                for ball in world.balls.iter_mut() {
                    let Some(pid) = ball.held_by.clone() else { continue };
                    let Some(player) = players.get(&pid) else {
                        // Player saiu segurando a bola → dropa.
                        ball.held_by = None;
                        continue;
                    };
                    let look = player.look.normalize();
                    ball.pos = Vec3::new(
                        player.pos.x + look.x * cfg.hand_forward,
                        player.pos.y + look.y * cfg.hand_forward - cfg.hand_drop,
                        player.pos.z + look.z * cfg.hand_forward,
                    );
                    ball.vel = Vec3::ZERO;
                }

                // Snapshot da posição Y antes do step pra detectar cruzamento.
                let prev_ys: Vec<(u32, f32)> = s.world.balls.iter()
                    .map(|b| (b.id, b.pos.y))
                    .collect();

                // Avança a física.
                s.world.step(SIM_DT);

                // Detecção de cesta: bola cruzou o plano do aro descendo,
                // dentro do círculo do aro. Reset e broadcast Cesta.
                let mut cestas: Vec<u32> = Vec::new();
                for ball in s.world.balls.iter_mut() {
                    if ball.held_by.is_some() { continue; }
                    let prev_y = prev_ys.iter().find(|(id, _)| *id == ball.id)
                        .map(|(_, y)| *y)
                        .unwrap_or(ball.pos.y);
                    let crossed_down = prev_y >= cfg.hoop_y && ball.pos.y < cfg.hoop_y;
                    if crossed_down && ball.vel.y < 0.0 {
                        let dx = ball.pos.x - cfg.hoop_x;
                        let dz = ball.pos.z - cfg.hoop_z;
                        if dx * dx + dz * dz < cfg.rim_radius * cfg.rim_radius {
                            cestas.push(ball.id);
                            ball.pos = ball.spawn;
                            ball.vel = Vec3::ZERO;
                        }
                    }
                }

                // Broadcast a ~20Hz.
                tick = tick.wrapping_add(1);
                let should_broadcast_state = tick % BROADCAST_EVERY_N_TICKS == 0;
                let state_msg = if should_broadcast_state {
                    Some(ServerMsg::State {
                        players: s.players.values().cloned().collect(),
                        balls: s.world.balls.clone(),
                    })
                } else {
                    None
                };
                drop(s); // libera o lock antes de qualquer envio

                if let Some(msg) = state_msg {
                    if let Ok(json) = serde_json::to_string(&msg) {
                        let _ = tx.send(json);
                    }
                }
                for ball_id in cestas {
                    let msg = ServerMsg::Cesta { ball_id };
                    if let Ok(json) = serde_json::to_string(&msg) {
                        let _ = tx.send(json);
                    }
                    tracing::info!("[court] CESTA! ball {ball_id}");
                }
            }
        });
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Join { name: String, color: String },
    Input { pos: Vec3, look: Vec3 },
    Pickup { ball_id: u32 },
    Shoot { ball_id: u32, dir: Vec3, force: f32 },
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome { player_id: String },
    State { players: Vec<Player>, balls: Vec<Ball> },
    Cesta { ball_id: u32 },
}

pub async fn ws_court(
    ws: WebSocketUpgrade,
    State(app): State<CourtApp>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, app))
}

async fn handle_socket(mut socket: WebSocket, app: CourtApp) {
    // 1. Espera o Join inicial.
    let (name, color) = loop {
        let Some(Ok(Message::Text(text))) = socket.recv().await else { return };
        match serde_json::from_str::<ClientMsg>(&text) {
            Ok(ClientMsg::Join { name, color }) => break (name, color),
            _ => continue,
        }
    };

    // 2. Registra player + manda Welcome.
    let player_id = app.next_id();
    {
        let mut s = app.state.lock().await;
        let eye = s.config.eye_height;
        let spawn_z = -s.config.length / 2.0 + 1.0;
        s.players.insert(player_id.clone(), Player {
            id: player_id.clone(),
            name: name.clone(),
            color,
            pos: Vec3::new(0.0, eye, spawn_z),
            look: Vec3::new(0.0, 0.0, 1.0),
        });
    }
    tracing::info!("[court] {name} ({player_id}) joined");

    let welcome = ServerMsg::Welcome { player_id: player_id.clone() };
    if let Ok(json) = serde_json::to_string(&welcome) {
        if socket.send(Message::Text(json.into())).await.is_err() {
            return;
        }
    }

    // 3. Loop principal: recebe inputs do cliente + repassa broadcasts.
    let mut rx = app.tx.subscribe();
    loop {
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(msg) = serde_json::from_str::<ClientMsg>(&text) {
                            handle_client_msg(msg, &player_id, &app.state).await;
                        }
                    }
                    _ => break, // disconnect ou erro
                }
            }
            broadcast = rx.recv() => {
                let Ok(json) = broadcast else { continue };
                if socket.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    }

    // 4. Cleanup: remove o player + libera bolas que ele segurava.
    let mut s = app.state.lock().await;
    s.players.remove(&player_id);
    for ball in s.world.balls.iter_mut() {
        if ball.held_by.as_deref() == Some(&player_id) {
            ball.held_by = None;
        }
    }
    tracing::info!("[court] {name} ({player_id}) left");
}

async fn handle_client_msg(msg: ClientMsg, pid: &str, state: &SharedCourt) {
    let mut s = state.lock().await;
    let cfg = s.config;
    match msg {
        ClientMsg::Join { .. } => { /* já tratado */ }
        ClientMsg::Input { pos, look } => {
            if let Some(p) = s.players.get_mut(pid) {
                p.pos = pos;
                p.look = look;
            }
        }
        ClientMsg::Pickup { ball_id } => {
            let player_pos = match s.players.get(pid) {
                Some(p) => p.pos,
                None => return,
            };
            if let Some(ball) = s.world.balls.iter_mut().find(|b| b.id == ball_id) {
                if ball.held_by.is_none()
                    && ball.pos.sub(player_pos).length() < cfg.pickup_range
                {
                    ball.held_by = Some(pid.to_string());
                    ball.vel = Vec3::ZERO;
                }
            }
        }
        ClientMsg::Shoot { ball_id, dir, force } => {
            if let Some(ball) = s.world.balls.iter_mut().find(|b| b.id == ball_id) {
                if ball.held_by.as_deref() == Some(pid) {
                    ball.held_by = None;
                    let speed = force.clamp(0.0, 1.0) * cfg.max_shoot_speed;
                    ball.vel = dir.normalize().scale(speed);
                    ball.pos.y += 0.05;
                }
            }
        }
    }
}

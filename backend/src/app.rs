use axum::response::Redirect;
use axum::Router;
use tower_http::services::ServeDir;

use crate::transport::court::{get_config, ws_court, CourtApp, CourtConfig};
use crate::transport::http::get_cube_mesh;
use crate::transport::websocket::ws_handler;

pub fn create_router() -> Router {
    let frontend_dir =
        std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "../frontend".to_string());
    let vendor_dir = std::env::var("VENDOR_DIR").unwrap_or_else(|_| "../vendor".to_string());

    let court_app = CourtApp::new(CourtConfig::DEFAULT);

    Router::new()
        .route("/", axum::routing::get(|| async { Redirect::permanent("/pages/index.html") }))
        .route("/ws", axum::routing::get(ws_handler))
        .route("/ws/court", axum::routing::get(ws_court))
        .route("/api/mesh/cube", axum::routing::get(get_cube_mesh))
        .route("/api/court/config", axum::routing::get(get_config))
        .nest_service("/vendor", ServeDir::new(vendor_dir))
        .fallback_service(ServeDir::new(frontend_dir))
        .with_state(court_app)
}

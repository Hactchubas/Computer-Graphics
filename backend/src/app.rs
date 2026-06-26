use axum::response::Redirect;
use axum::Router;
use tower_http::services::ServeDir;

use crate::transport::http::get_cube_mesh;
use crate::transport::websocket::ws_handler;

pub fn create_router() -> Router {
    let frontend_dir =
        std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "../frontend".to_string());
    let vendor_dir = std::env::var("VENDOR_DIR").unwrap_or_else(|_| "../vendor".to_string());

    Router::new()
        .route("/", axum::routing::get(|| async { Redirect::permanent("/pages/index.html") }))
        .route("/ws", axum::routing::get(ws_handler))
        .route("/api/mesh/cube", axum::routing::get(get_cube_mesh))
        .nest_service("/vendor", ServeDir::new(vendor_dir))
        .fallback_service(ServeDir::new(frontend_dir))
}

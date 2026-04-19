use axum::response::Redirect;
use axum::Router;
use tower_http::services::ServeDir;

use crate::transport::websocket::ws_handler;

pub fn create_router() -> Router {
    let frontend_dir =
        std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "../frontend".to_string());

    Router::new()
        .route("/", axum::routing::get(|| async { Redirect::permanent("/pages/index.html") }))
        .route("/ws", axum::routing::get(ws_handler))
        .fallback_service(ServeDir::new(frontend_dir))
}

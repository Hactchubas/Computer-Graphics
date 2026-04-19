mod app;
mod engine;
mod transport;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = app::create_router();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    tracing::info!("Listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}

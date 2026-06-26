use axum::Json;

use crate::engine::mesh::{cube_colored, CubeMesh};

pub async fn get_cube_mesh() -> Json<CubeMesh> {
    Json(cube_colored())
}

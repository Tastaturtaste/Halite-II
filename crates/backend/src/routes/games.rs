use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use halite_api_types::games::{GameReplay, GamesResponse};
use halite_core::games;

use super::{ApiError, error};
use crate::mapping;

pub async fn list() -> Json<GamesResponse> {
    tracing::info!("listing games");

    let games = games::list()
        .into_iter()
        .map(mapping::game_summary)
        .collect();

    Json(GamesResponse { games })
}

pub async fn get_game(Path(id): Path<u64>) -> Result<Json<GameReplay>, ApiError> {
    tracing::info!(game_id = id, "fetching game replay metadata");

    let replay = games::get(id).ok_or_else(|| error(StatusCode::NOT_FOUND, "game not found"))?;

    Ok(Json(mapping::game_replay(replay)))
}

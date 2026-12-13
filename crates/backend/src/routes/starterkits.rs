use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use halite_api_types::starterkits::StarterKitsResponse;
use halite_core::starterkits::{self, DirEntry};

use super::{ApiError, AppState, error};
use crate::mapping;

/// Reads the airesources directory and lets the core decide which entries are
/// starter kits.
pub async fn list(State(state): State<AppState>) -> Result<Json<StarterKitsResponse>, ApiError> {
    tracing::info!(directory = %state.airesources.display(), "listing starterkits");

    let mut entries = tokio::fs::read_dir(&state.airesources)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("cannot read airesources directory: {err}"),
            )
        })?;

    let mut dir_entries = Vec::new();
    while let Some(entry) = entries.next_entry().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("cannot read airesources entry: {err}"),
        )
    })? {
        let name = entry.file_name().to_string_lossy().to_string();
        if !starterkits::is_candidate(&name) {
            continue;
        }

        let file_type = entry.file_type().await.map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("cannot inspect airesources entry: {err}"),
            )
        })?;

        dir_entries.push(DirEntry::new(name, file_type.is_dir()));
    }

    let starterkits: Vec<_> = starterkits::list(dir_entries)
        .into_iter()
        .map(mapping::starterkit)
        .collect();

    tracing::info!(count = starterkits.len(), "starterkits listed");

    Ok(Json(StarterKitsResponse { starterkits }))
}

pub async fn download(Path(name): Path<String>) -> ApiError {
    tracing::info!(starterkit = %name, "starterkit download requested");

    error(StatusCode::NOT_IMPLEMENTED, "downloads not implemented yet")
}

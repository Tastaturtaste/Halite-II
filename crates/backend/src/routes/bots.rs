use axum::Json;
use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use halite_api_types::bots::{BotsResponse, UploadResponse};
use halite_core::bots;

use super::{ApiError, AppState, error, session_email};
use crate::mapping;

pub async fn upload(
    State(state): State<AppState>,
    jar: CookieJar,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, ApiError> {
    let email = session_email(&state, &jar)
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "not logged in"))?;

    tracing::info!(email = %email, "bot upload started");

    // No domain rules for uploads exist yet, so this stays shell-only for now.
    while let Some(field) = multipart.next_field().await.map_err(|err| {
        error(
            StatusCode::BAD_REQUEST,
            format!("invalid multipart body: {err}"),
        )
    })? {
        let field_name = field.name().unwrap_or_default().to_string();
        let file_name = field.file_name().unwrap_or_default().to_string();

        if field_name != "bot" {
            tracing::info!(field = %field_name, "skipping non-bot upload field");
            continue;
        }

        let data = field.bytes().await.map_err(|err| {
            error(
                StatusCode::BAD_REQUEST,
                format!("cannot read upload: {err}"),
            )
        })?;

        tracing::info!(
            email = %email,
            file_name = %file_name,
            size_bytes = data.len(),
            "bot file received (not stored)"
        );
    }

    Ok(Json(UploadResponse { ok: true }))
}

pub async fn my_bots(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<BotsResponse>, ApiError> {
    let email = session_email(&state, &jar)
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "not logged in"))?;

    tracing::info!(email = %email, "listing bots");

    let bots = bots::my_bots(&email)
        .into_iter()
        .map(mapping::bot)
        .collect();

    Ok(Json(BotsResponse { bots }))
}

//! API routes: thin handlers that extract requests, delegate to the core, and
//! map results to DTOs.

pub mod auth;
pub mod bots;
pub mod games;
pub mod starterkits;

use std::path::PathBuf;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_extra::extract::CookieJar;
use halite_api_types::error::ErrorBody;
use halite_core::auth::{AuthError, Email};

use crate::session::{self, SessionStore};

/// Shared state of all handlers.
#[derive(Debug, Clone)]
pub struct AppState {
    pub sessions: SessionStore,
    pub airesources: PathBuf,
}

/// Builds the `/api` router. Static file serving is attached in `main`.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/auth/login", post(auth::login))
        .route("/me", get(auth::me))
        .route("/logout", post(auth::logout))
        .route("/starterkits", get(starterkits::list))
        .route("/starterkits/{name}/download", get(starterkits::download))
        .route("/bots/upload", post(bots::upload))
        .route("/users/me/bots", get(bots::my_bots))
        .route("/games", get(games::list))
        .route("/games/{id}", get(games::get_game))
        .fallback(not_found)
        .with_state(state);

    Router::new().nest("/api", api)
}

/// Name of the cookie holding the session token.
pub const SESSION_COOKIE: &str = "halite_session";

/// An API error, rendered as `{"error": message}` with the given status.
#[derive(Debug)]
pub struct ApiError(StatusCode, Json<ErrorBody>);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

impl From<AuthError> for ApiError {
    fn from(err: AuthError) -> Self {
        error(StatusCode::BAD_REQUEST, err.to_string())
    }
}

/// Looks up the email for the session cookie, if there is a valid session.
#[must_use]
pub fn session_email(state: &AppState, jar: &CookieJar) -> Option<Email> {
    jar.get(SESSION_COOKIE)
        .and_then(|cookie| session::get(&state.sessions, cookie.value()))
}

pub fn error(status: StatusCode, message: impl Into<String>) -> ApiError {
    ApiError(
        status,
        Json(ErrorBody {
            error: message.into(),
        }),
    )
}

async fn not_found() -> ApiError {
    error(StatusCode::NOT_FOUND, "not found")
}

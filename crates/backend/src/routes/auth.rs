use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use halite_api_types::auth::{LoginRequest, MeResponse};
use halite_core::auth::Email;

use super::{ApiError, AppState, SESSION_COOKIE, error, session_email};
use crate::{mapping, session};

/// Any valid-looking email is auto-logged-in; no OTP is sent at this stage.
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(request): Json<LoginRequest>,
) -> Result<(CookieJar, Json<MeResponse>), ApiError> {
    tracing::info!(email = %request.email, "login requested");

    let email = Email::parse(&request.email)?;

    // Placeholder until OTP delivery exists: skip `AuthFlow::request_login` and
    // `AuthFlow::verify_otp` and log the user in directly.
    let token = session::create(&state.sessions, email.clone());
    let cookie = Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .build();

    Ok((jar.add(cookie), Json(mapping::me(&email))))
}

pub async fn me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<MeResponse>, ApiError> {
    tracing::info!(
        has_session = jar.get(SESSION_COOKIE).is_some(),
        "session lookup requested"
    );

    match session_email(&state, &jar) {
        Some(email) => Ok(Json(mapping::me(&email))),
        None => Err(error(StatusCode::UNAUTHORIZED, "not logged in")),
    }
}

pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> (CookieJar, StatusCode) {
    let removed = jar
        .get(SESSION_COOKIE)
        .is_some_and(|cookie| session::remove(&state.sessions, cookie.value()));
    tracing::info!(removed, "logout requested");

    (
        jar.remove(Cookie::from(SESSION_COOKIE)),
        StatusCode::NO_CONTENT,
    )
}

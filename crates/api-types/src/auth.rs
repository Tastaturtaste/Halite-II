//! Auth and account DTOs.

use serde::{Deserialize, Serialize};

/// `POST /api/auth/login` body.
#[derive(Debug, Clone, Deserialize)]
pub struct LoginRequest {
    #[serde(default)]
    pub email: String,
}

/// The identity of the logged-in user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MeResponse {
    pub email: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_request_email_defaults_to_empty() {
        let request: LoginRequest = serde_json::from_str("{}").unwrap();
        assert_eq!(request.email, "");
    }
}

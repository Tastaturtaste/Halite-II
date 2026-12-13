//! Error DTO shared by all endpoints.

use serde::Serialize;

/// JSON body returned for every API error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorBody {
    pub error: String,
}

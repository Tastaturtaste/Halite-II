//! Starter kit DTOs.

use serde::Serialize;

/// A downloadable starter kit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StarterKit {
    pub name: String,
    pub language: String,
    #[serde(rename = "downloadUrl")]
    pub download_url: String,
}

/// `GET /api/starterkits` response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StarterKitsResponse {
    pub starterkits: Vec<StarterKit>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn starter_kit_uses_frontend_field_names() {
        let kit = StarterKit {
            name: "Python3".to_string(),
            language: "Python 3".to_string(),
            download_url: "/api/starterkits/Python3/download".to_string(),
        };

        assert_eq!(
            serde_json::to_value(kit).unwrap(),
            json!({
                "name": "Python3",
                "language": "Python 3",
                "downloadUrl": "/api/starterkits/Python3/download",
            })
        );
    }
}

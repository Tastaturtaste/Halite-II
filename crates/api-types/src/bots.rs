//! Bot DTOs.

use serde::Serialize;

/// `POST /api/bots/upload` response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UploadResponse {
    pub ok: bool,
}

/// A bot and its statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bot {
    pub id: u64,
    pub name: String,
    pub language: String,
    pub rank: u64,
    #[serde(rename = "gamesPlayed")]
    pub games_played: u64,
    #[serde(rename = "uploadDate")]
    pub upload_date: String,
}

/// `GET /api/users/me/bots` response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BotsResponse {
    pub bots: Vec<Bot>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bot_uses_frontend_field_names() {
        let bot = Bot {
            id: 1,
            name: "Settler".to_string(),
            language: "Python 3".to_string(),
            rank: 42,
            games_played: 1337,
            upload_date: "2026-11-01".to_string(),
        };

        assert_eq!(
            serde_json::to_value(bot).unwrap(),
            json!({
                "id": 1,
                "name": "Settler",
                "language": "Python 3",
                "rank": 42,
                "gamesPlayed": 1337,
                "uploadDate": "2026-11-01",
            })
        );
    }
}

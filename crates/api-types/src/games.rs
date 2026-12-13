//! Game DTOs.

use serde::Serialize;

/// A game in the game list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameSummary {
    pub id: u64,
    pub name: String,
}

/// `GET /api/games` response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GamesResponse {
    pub games: Vec<GameSummary>,
}

/// `GET /api/games/{id}` response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameReplay {
    pub id: u64,
    #[serde(rename = "mapWidth")]
    pub map_width: u64,
    #[serde(rename = "mapHeight")]
    pub map_height: u64,
    pub players: Vec<String>,
    pub turns: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn game_replay_uses_frontend_field_names() {
        let replay = GameReplay {
            id: 7,
            map_width: 240,
            map_height: 160,
            players: vec!["Settler".to_string()],
            turns: 300,
        };

        assert_eq!(
            serde_json::to_value(replay).unwrap(),
            json!({
                "id": 7,
                "mapWidth": 240,
                "mapHeight": 160,
                "players": ["Settler"],
                "turns": 300,
            })
        );
    }
}

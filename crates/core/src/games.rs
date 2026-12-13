//! Game domain: listing games and their replay metadata.

/// A game as shown in the game list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSummary {
    pub id: u64,
    pub name: String,
}

/// Metadata for a recorded game replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameReplay {
    pub id: u64,
    pub map_width: u64,
    pub map_height: u64,
    pub players: Vec<String>,
    pub turns: u64,
}

/// Lists the available games.
///
/// Placeholder fixtures until real game storage exists.
#[must_use]
pub fn list() -> Vec<GameSummary> {
    (1..=3)
        .map(|id| GameSummary {
            id,
            name: format!("Game #{id}"),
        })
        .collect()
}

/// Returns the replay metadata for `id`.
///
/// Placeholder fixture until real game storage exists; every id currently
/// resolves to the same dummy replay.
/// TODO: return `None` for unknown ids once real game storage exists.
#[must_use]
pub fn get(id: u64) -> Option<GameReplay> {
    Some(GameReplay {
        id,
        map_width: 240,
        map_height: 160,
        players: vec!["Settler".to_string(), "SettlerCopy".to_string()],
        turns: 300,
    })
}

//! Converts pure core domain values into API DTOs.
//!
//! The core deliberately does not depend on `halite-api-types`, so the shell
//! owns this mapping.

use halite_api_types::{auth, bots, games, starterkits};

pub fn me(email: &halite_core::auth::Email) -> auth::MeResponse {
    auth::MeResponse {
        email: email.as_str().to_string(),
    }
}

pub fn starterkit(info: halite_core::starterkits::StarterKitInfo) -> starterkits::StarterKit {
    starterkits::StarterKit {
        download_url: format!("/api/starterkits/{}/download", info.name),
        name: info.name,
        language: info.language,
    }
}

pub fn game_summary(game: halite_core::games::GameSummary) -> games::GameSummary {
    games::GameSummary {
        id: game.id,
        name: game.name,
    }
}

pub fn game_replay(replay: halite_core::games::GameReplay) -> games::GameReplay {
    games::GameReplay {
        id: replay.id,
        map_width: replay.map_width,
        map_height: replay.map_height,
        players: replay.players,
        turns: replay.turns,
    }
}

pub fn bot(bot: halite_core::bots::BotStats) -> bots::Bot {
    bots::Bot {
        id: bot.id,
        name: bot.name,
        language: bot.language,
        rank: bot.rank,
        games_played: bot.games_played,
        upload_date: bot.upload_date,
    }
}

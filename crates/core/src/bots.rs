//! Bot domain: the bots a user has uploaded and their statistics.

use crate::auth::Email;

/// A user's bot together with its competition statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotStats {
    pub id: u64,
    pub name: String,
    pub language: String,
    pub rank: u64,
    pub games_played: u64,
    pub upload_date: String,
}

/// Lists the bots of the given user.
///
/// Placeholder fixture until real bot storage exists; every user currently
/// sees the same dummy bot.
#[must_use]
pub fn my_bots(_email: &Email) -> Vec<BotStats> {
    vec![BotStats {
        id: 1,
        name: "Settler".to_string(),
        language: "Python 3".to_string(),
        rank: 42,
        games_played: 1337,
        upload_date: "2026-11-01".to_string(),
    }]
}

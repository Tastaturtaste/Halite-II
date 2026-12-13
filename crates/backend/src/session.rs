//! Shell-side session storage: owns the lock and generates random tokens,
//! delegating all session semantics to the core.

use std::sync::{Arc, RwLock};

use halite_core::auth::{Email, Sessions};

pub type SessionStore = Arc<RwLock<Sessions>>;

pub fn new_store() -> SessionStore {
    Arc::new(RwLock::new(Sessions::new()))
}

/// Generates a session token (randomness is a shell concern) and registers it
/// in the core session table.
pub fn create(sessions: &SessionStore, email: Email) -> String {
    let token = uuid::Uuid::new_v4().to_string();
    sessions
        .write()
        .expect("session lock poisoned")
        .insert(token.clone(), email);
    token
}

/// Returns the email belonging to `token`, if the session exists.
pub fn get(sessions: &SessionStore, token: &str) -> Option<Email> {
    sessions
        .read()
        .expect("session lock poisoned")
        .get(token)
        .cloned()
}

/// Removes the session for `token`.
pub fn remove(sessions: &SessionStore, token: &str) -> bool {
    sessions
        .write()
        .expect("session lock poisoned")
        .remove(token)
}

//! Data transfer objects for communication with the frontend.
//!
//! This crate contains no IO and no domain logic; the shapes are kept in sync
//! with `website/frontend/src/api.ts`.

pub mod auth;
pub mod bots;
pub mod error;
pub mod games;
pub mod starterkits;

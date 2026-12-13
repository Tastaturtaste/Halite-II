//! Pure domain logic for the Halite II website backend.
//!
//! This crate contains no IO, randomness, or time access. Every function is a
//! synchronous, deterministic transformation of its inputs. Effects the domain
//! requires are requested by returning decisions to the shell, which performs
//! them (see `Architecture.md`).

pub mod auth;
pub mod bots;
pub mod games;
pub mod starterkits;

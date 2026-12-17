//! Offline duel engine. The browser sends only the index of a legal move.
//! A seed and the move history are sufficient to reconstruct a saved game.
mod bridge;
mod deck;
pub mod duel;
pub mod flavor;

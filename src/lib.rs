//! A library for reading and manipulating tmux state.
//!
//! See the project README for an overview.

pub mod error;

pub mod layout;
mod ops;
pub mod state;
mod tmux;
mod transport;
pub mod utils;
pub(crate) mod wire;

pub use tmux::{Server, Tmux};

/// Convenience type alias for the crate's fallible operations.
pub type Result<T> = std::result::Result<T, error::Error>;

//! `casino-config` — Layer 1 domain types, configuration, and platform constants.
//!
//! This crate contains pure domain types and configuration that have no
//! dependencies on async runtimes, HTTP libraries, or Polars.
//! It corresponds roughly to `polars-dtype` + `polars-schema` in the Polars ecosystem.
//!
//! ## Layer position
//! ```text
//! casino-error  (L0)
//!     └── casino-config  (L1, this crate)
//! ```
//!
//! ## Contents
//! - [`config`] — Platform configuration (API keys, data paths)
//! - [`constants`] — Path and value constants for the casino ecosystem
//! - [`prelude`] — Convenience re-exports

pub mod config;
pub mod constants;
pub mod prelude;

// Top-level re-exports matching the casino-core public API for backward compat.
pub use config::{Config, personal_data_root, test_data_root};
pub use constants::*;

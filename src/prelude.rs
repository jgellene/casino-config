//! Convenience re-exports for `casino-config`.
//!
//! Import everything with:
//! ```rust,ignore
//! use casino_config::prelude::*;
//! ```

pub use crate::config::{Config, personal_data_root, test_data_root};
pub use crate::constants::paths::*;
pub use crate::constants::values::*;
pub use crate::constants::CACHE_CUTOFF_DATE;

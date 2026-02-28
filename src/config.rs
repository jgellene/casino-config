// Based on polyio 0.13.0
// Copyright (C) 2019-2020 Daniel Mueller <deso@posteo.net>
// Revisions (C) 2023 Yorkville Research Partners, LLC
// <admin@yorkville-research.com> SPDX-License-Identifier: GPL-3.0-or-later
//! Platform configuration — API key, data-storage root, and TOML loading.
//!
//! Reads `casino-settings.toml` on instantiation via [`Config::default`]; falls
//! back to compile-time constants when the file is absent.
use std::path::PathBuf;

use config_file::FromConfigFile;


/// Configuration loaded from `casino-settings.toml`, or from compile-time
/// defaults when the file is absent.  Access fields via [`Config::api_key`]
/// and [`Config::data_root`]; direct field access is private.
#[derive(Debug, serde::Deserialize, PartialEq)]
pub struct Config {
    data_root: String,
    api_key: String,
}

impl Default for Config {
    /// Tries [`CONFIG_FILE`] first; on failure uses [`DATA_ROOT`] / [`API_KEY`].
    /// Never panics.
    fn default() -> Self {
        if let Ok(config) = Config::from_config_file(CONFIG_FILE) {
            config
        } else {
            // Default values if config file is not found
            Config {
                data_root: DATA_ROOT.to_string(),
                api_key: API_KEY.to_string(),
            }
        }
    }
}

impl Config {
    /// Returns a reference to the API key string.
    pub fn api_key(&self) -> &str { &self.api_key }
    /// Returns a reference to the data root path string.
    pub fn data_root(&self) -> &str { &self.data_root }
}

/// Private implementation that holds the Unix data-root default path.
#[allow(dead_code)]
#[cfg(unix)]
static DATA_ROOT: &str = "/media/yrp/HD3/Shared/Projects/casinodata/data/api";

/// Private implementation that holds the Windows data-root default path.
#[allow(dead_code)]
#[cfg(windows)]
static DATA_ROOT: &str = "D:/Shared/Projects/casinodata/data/api";
#[allow(dead_code)]
#[cfg(unix)]
static DATA_ROOT_1Q2025: &str =
    "/media/yrp/HD3/Shared/Projects/casinodata/data/api/1Q2025";

/// Private implementation that holds the Q1-2025 data-root path (Windows).
#[allow(dead_code)]
#[cfg(windows)]
static DATA_ROOT_1Q2025: &str = "D:/Shared/Projects/casinodata/data/api/1Q2025";

/// Private implementation that holds the test data-root path (Unix).
#[allow(dead_code)]
#[cfg(unix)]
static DATA_ROOT_TEST: &str =
    "/media/yrp/HD3/Shared/Projects/casinodata/data/api/test";

/// Private implementation that holds the test data-root path (Windows).
#[allow(dead_code)]
#[cfg(windows)]
static DATA_ROOT_TEST: &str = "D:/Shared/Projects/casinodata/data/api/test";

/// Private implementation that holds the TOML config file path (Unix).
#[allow(dead_code)]
#[cfg(unix)]
static CONFIG_FILE: &str = "/home/yrp/casino/casino-settings.toml";

/// Private implementation that holds the TOML config file path (Windows).
/// Empty string causes [`Config::default`] to fall back to compile-time defaults.
#[allow(dead_code)]
#[cfg(windows)]
static CONFIG_FILE: &str = "";

/// Private implementation that stores the fallback polygon.io API key.
#[allow(dead_code)]
static API_KEY: &str = "CPuj_S62Z4Tpx_Xixhffsef2bZY6ggQB";

/// Returns the `data_root` string from [`Config::default`].
/// Falls back to the compile-time [`DATA_ROOT`] constant when the config file is absent.
#[allow(dead_code)]
pub fn personal_data_root() -> String {
    Config::default().data_root
}

/// Returns `<data_root>/test` as a string; convenience alias for [`personal_data_root`]` + "/test"`.
#[allow(dead_code)]
pub fn test_data_root() -> String {
    PathBuf::from(Config::default().data_root)
        .join("test")
        .to_str()
        .unwrap()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn test_config() -> Result<(), Box<dyn std::error::Error>> {
        let config = Config::from_config_file(CONFIG_FILE)?;
        assert_eq!(config, Config::default());
        assert_eq!(config.api_key, API_KEY.to_string());
        assert_eq!(config.data_root, DATA_ROOT.to_string());
        assert_eq!(test_data_root(), DATA_ROOT_TEST.to_string());
        assert_eq!(personal_data_root(), DATA_ROOT.to_string());
        Ok(())
    }
}

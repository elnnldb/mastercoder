//! Lab 21-01 — Typed config
//!
//! # Learn the hard way
//!
//! `std::env::var` sprinkled everywhere = silent wrong defaults in prod.
//! Parse a map once; reject bad values with a typed error.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub workers: u32,
    pub debug: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    Missing(&'static str),
    Invalid(&'static str, String),
}

pub fn parse_config(raw: &HashMap<String, String>) -> Result<AppConfig, ConfigError> {
    let host = raw
        .get("HOST")
        .cloned()
        .filter(|s| !s.is_empty())
        .ok_or(ConfigError::Missing("HOST"))?;

    let port_s = raw.get("PORT").ok_or(ConfigError::Missing("PORT"))?;
    let port: u16 = port_s
        .parse()
        .map_err(|_| ConfigError::Invalid("PORT", port_s.clone()))?;
    if port == 0 {
        return Err(ConfigError::Invalid("PORT", port_s.clone()));
    }

    let workers = match raw.get("WORKERS") {
        None => 4,
        Some(s) => s
            .parse::<u32>()
            .map_err(|_| ConfigError::Invalid("WORKERS", s.clone()))
            .and_then(|n| {
                if n == 0 {
                    Err(ConfigError::Invalid("WORKERS", s.clone()))
                } else {
                    Ok(n)
                }
            })?,
    };

    let debug = match raw.get("DEBUG").map(|s| s.as_str()) {
        None | Some("0") | Some("false") | Some("FALSE") => false,
        Some("1") | Some("true") | Some("TRUE") => true,
        Some(other) => return Err(ConfigError::Invalid("DEBUG", other.to_string())),
    };

    Ok(AppConfig {
        host,
        port,
        workers,
        debug,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn parses_with_defaults() {
        let cfg = parse_config(&map(&[("HOST", "0.0.0.0"), ("PORT", "8080")])).unwrap();
        assert_eq!(
            cfg,
            AppConfig {
                host: "0.0.0.0".into(),
                port: 8080,
                workers: 4,
                debug: false,
            }
        );
    }

    #[test]
    fn rejects_bad_port() {
        assert!(matches!(
            parse_config(&map(&[("HOST", "h"), ("PORT", "nope")])),
            Err(ConfigError::Invalid("PORT", _))
        ));
        assert!(matches!(
            parse_config(&map(&[("HOST", "h"), ("PORT", "0")])),
            Err(ConfigError::Invalid("PORT", _))
        ));
    }

    #[test]
    fn debug_true() {
        let cfg = parse_config(&map(&[
            ("HOST", "localhost"),
            ("PORT", "3000"),
            ("WORKERS", "2"),
            ("DEBUG", "true"),
        ]))
        .unwrap();
        assert!(cfg.debug);
        assert_eq!(cfg.workers, 2);
    }
}

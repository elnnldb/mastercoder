//! Lab 04-02 — Validate on build
//!
//! **WHY:** Fail at construction, not on first request.
//! **WORKED EXAMPLE:** builder returns Result with field-level errors.
//! **HARD MODE:** rebuild; accumulate multiple validation errors.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub endpoint: String,
    pub timeout_ms: u64,
    pub max_retries: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub fields: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ClientConfigBuilder {
    endpoint: String,
    timeout_ms: u64,
    max_retries: u32,
}

impl ClientConfigBuilder {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            timeout_ms: 10_000,
            max_retries: 2,
        }
    }

    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    pub fn max_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    pub fn build(self) -> Result<ClientConfig, ConfigError> {
        let mut fields = Vec::new();
        if !(self.endpoint.starts_with("https://") || self.endpoint.starts_with("http://")) {
            fields.push("endpoint".into());
        }
        if self.timeout_ms == 0 || self.timeout_ms > 120_000 {
            fields.push("timeout_ms".into());
        }
        if self.max_retries > 10 {
            fields.push("max_retries".into());
        }
        if !fields.is_empty() {
            return Err(ConfigError { fields });
        }
        Ok(ClientConfig {
            endpoint: self.endpoint,
            timeout_ms: self.timeout_ms,
            max_retries: self.max_retries,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_config() {
        let c = ClientConfigBuilder::new("https://api.example")
            .timeout_ms(5_000)
            .build()
            .unwrap();
        assert_eq!(c.max_retries, 2);
    }

    #[test]
    fn accumulates_errors() {
        let err = ClientConfigBuilder::new("ftp://bad")
            .timeout_ms(0)
            .max_retries(99)
            .build()
            .unwrap_err();
        assert!(err.fields.contains(&"endpoint".into()));
        assert!(err.fields.contains(&"timeout_ms".into()));
        assert!(err.fields.contains(&"max_retries".into()));
    }
}

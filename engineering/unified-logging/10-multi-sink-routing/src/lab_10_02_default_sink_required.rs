//! Lab 10-02 — Default sink required
//!
//! **WHY:** No default means silent loss.
//! **WORKED EXAMPLE:** Router construction fails without default.
//! **HARD MODE:** Wipe; rebuild Router::new.
//! **FIDELITY:** Fail-closed router construction.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Router {
    pub default_sink: String,
    pub sinks: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouterError {
    MissingDefault,
    EmptyDefault,
}

impl Router {
    pub fn new(default_sink: Option<&str>, sinks: &[&str]) -> Result<Self, RouterError> {
        let Some(d) = default_sink else {
            return Err(RouterError::MissingDefault);
        };
        if d.trim().is_empty() {
            return Err(RouterError::EmptyDefault);
        }
        Ok(Self {
            default_sink: d.to_string(),
            sinks: sinks.iter().map(|s| (*s).to_string()).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_default() {
        assert_eq!(Router::new(None, &["a"]), Err(RouterError::MissingDefault));
        assert_eq!(Router::new(Some("  "), &["a"]), Err(RouterError::EmptyDefault));
    }

    #[test]
    fn builds_with_default() {
        let r = Router::new(Some("stdout"), &["pager"]).unwrap();
        assert_eq!(r.default_sink, "stdout");
    }
}

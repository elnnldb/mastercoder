//! Lab 16-02 — Atomic swap on valid config
//!
//! **WHY:** Hot reload applies only after validation; keep last-good config.
//! **WORKED EXAMPLE:** try_swap returns false and preserves old on invalid.
//! **HARD MODE:** Wipe; rebuild last-good swap.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub version: u64,
    pub label: String,
}

#[derive(Debug)]
pub struct RuntimeConfig {
    current: Snapshot,
}

impl RuntimeConfig {
    pub fn new(initial: Snapshot) -> Self {
        Self { current: initial }
    }

    pub fn current(&self) -> &Snapshot {
        &self.current
    }

    /// `validate` must return Ok to swap.
    pub fn try_swap<F>(&mut self, next: Snapshot, validate: F) -> Result<(), &'static str>
    where
        F: FnOnce(&Snapshot) -> Result<(), &'static str>,
    {
        validate(&next)?;
        self.current = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_last_good_on_invalid() {
        let mut rt = RuntimeConfig::new(Snapshot {
            version: 1,
            label: "good".into(),
        });
        let err = rt.try_swap(
            Snapshot {
                version: 2,
                label: "".into(),
            },
            |s| {
                if s.label.is_empty() {
                    Err("empty label")
                } else {
                    Ok(())
                }
            },
        );
        assert!(err.is_err());
        assert_eq!(rt.current().version, 1);

        assert!(rt
            .try_swap(
                Snapshot {
                    version: 3,
                    label: "better".into(),
                },
                |s| {
                    if s.label.is_empty() {
                        Err("empty label")
                    } else {
                        Ok(())
                    }
                },
            )
            .is_ok());
        assert_eq!(rt.current().version, 3);
    }
}

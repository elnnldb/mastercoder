//! Lab 17-03 — Secret hygiene
//!
//! # Learn the hard way
//!
//! Secrets must not `Debug`, must not casually `Clone`, and should be
//! zeroized on drop. Logging a password once is enough to page you forever.

pub struct Secret(String);

impl Secret {
    pub fn new(s: impl Into<String>) -> Self {
        Secret(s.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn redacted(&self) -> &'static str {
        "***"
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        // Best-effort overwrite before heap free.
        unsafe {
            for b in self.0.as_bytes_mut() {
                *b = 0;
            }
        }
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("***")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact() {
        let s = Secret::new("hunter2");
        assert_eq!(s.expose(), "hunter2");
        assert_eq!(format!("{:?}", s), "***");
        assert_eq!(s.redacted(), "***");
    }
}

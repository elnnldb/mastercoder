//! Lab 00-02 — Host/CPU backend allowlist for local ML labs
//!
//! **WHY:** Labs must pin a deterministic local backend (cpu/host) so CI does not
//! silently depend on unavailable accelerators.
//! **WORKED EXAMPLE:** `"cpu"` and `"host"` pass; `"cuda:0"` is rejected unless
//! explicitly allowlisted via override.
//! **HARD MODE:** Wipe; rebuild BackendSpec parse + validate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendSpec {
    pub name: String,
    pub device_index: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendErr {
    Empty,
    Unsupported,
    AcceleratorRequiresOverride,
}

fn normalize(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

pub fn parse_backend(raw: &str) -> Result<BackendSpec, BackendErr> {
    let s = normalize(raw);
    if s.is_empty() {
        return Err(BackendErr::Empty);
    }
    if let Some((base, idx)) = s.split_once(':') {
        let device_index = idx.parse::<u32>().ok();
        if device_index.is_none() {
            return Err(BackendErr::Unsupported);
        }
        return Ok(BackendSpec {
            name: base.to_string(),
            device_index,
        });
    }
    Ok(BackendSpec {
        name: s,
        device_index: None,
    })
}

/// Accept only cpu/host for default lab runs.
pub fn validate_backend(spec: &BackendSpec, allow_accel: bool) -> Result<(), BackendErr> {
    match spec.name.as_str() {
        "cpu" | "host" => Ok(()),
        "cuda" | "mps" | "rocm" if allow_accel => Ok(()),
        "cuda" | "mps" | "rocm" => Err(BackendErr::AcceleratorRequiresOverride),
        _ => Err(BackendErr::Unsupported),
    }
}

pub fn backend_ok(name: &str) -> bool {
    parse_backend(name)
        .and_then(|s| validate_backend(&s, false))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_and_host_pass() {
        assert!(backend_ok("cpu"));
        assert!(backend_ok("HOST"));
        let s = parse_backend("cpu").unwrap();
        assert_eq!(s.name, "cpu");
        assert!(validate_backend(&s, false).is_ok());
    }

    #[test]
    fn cuda_denied_without_override() {
        let s = parse_backend("cuda:0").unwrap();
        assert_eq!(s.device_index, Some(0));
        assert_eq!(
            validate_backend(&s, false),
            Err(BackendErr::AcceleratorRequiresOverride)
        );
        assert!(!backend_ok("cuda:0"));
        assert!(validate_backend(&s, true).is_ok());
    }

    #[test]
    fn empty_and_unknown_fail() {
        assert_eq!(parse_backend("  "), Err(BackendErr::Empty));
        assert_eq!(
            validate_backend(
                &BackendSpec {
                    name: "tpu".into(),
                    device_index: None
                },
                true
            ),
            Err(BackendErr::Unsupported)
        );
    }
}

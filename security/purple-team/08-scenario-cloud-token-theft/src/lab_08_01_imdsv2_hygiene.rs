//! Lab 08-01 — IMDSv2 hygiene checks
//!
//! **WHY:** Require hop-limit / session-oriented IMDS as a control — not an attack guide.
//! **WORKED EXAMPLE:** Instance config must require IMDSv2 (no IMDSv1).
//! **HARD MODE:** Wipe; rebuild hygiene gate.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct ImdsConfig {
    pub http_tokens: String, // required | optional
    pub hop_limit: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImdsHygieneError {
    ImdsV1Allowed,
    HopLimitTooHigh,
}

/// Defender hygiene: http_tokens must be "required" and hop_limit <= 1 for typical single-hop.
pub fn imds_hygiene_ok(cfg: &ImdsConfig) -> Result<(), ImdsHygieneError> {
    if cfg.http_tokens != "required" {
        return Err(ImdsHygieneError::ImdsV1Allowed);
    }
    if cfg.hop_limit > 1 {
        return Err(ImdsHygieneError::HopLimitTooHigh);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_imdsv2() {
        assert_eq!(
            imds_hygiene_ok(&ImdsConfig {
                http_tokens: "required".into(),
                hop_limit: 1,
            }),
            Ok(())
        );
    }

    #[test]
    fn rejects_optional_and_high_hop() {
        assert_eq!(
            imds_hygiene_ok(&ImdsConfig {
                http_tokens: "optional".into(),
                hop_limit: 1,
            }),
            Err(ImdsHygieneError::ImdsV1Allowed)
        );
        assert_eq!(
            imds_hygiene_ok(&ImdsConfig {
                http_tokens: "required".into(),
                hop_limit: 2,
            }),
            Err(ImdsHygieneError::HopLimitTooHigh)
        );
    }
}

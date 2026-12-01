//! Lab 13-01 — OTP/CAPTCHA delivery gate
//! Failure modes: partial-flags

#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub rfc_vectors: bool,
    pub skew_window: bool,
    pub replay_store: bool,
    pub captcha_bind: bool,
    pub rate_lockout: bool,
    pub accessible_alt: bool,
}

pub fn gate(f: Flags) -> bool {
    f.rfc_vectors && f.skew_window && f.replay_store && f.captcha_bind && f.rate_lockout && f.accessible_alt
}

pub fn missing(f: Flags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.rfc_vectors { m.push("rfc_vectors"); }
    if !f.skew_window { m.push("skew_window"); }
    if !f.replay_store { m.push("replay_store"); }
    if !f.captcha_bind { m.push("captcha_bind"); }
    if !f.rate_lockout { m.push("rate_lockout"); }
    if !f.accessible_alt { m.push("accessible_alt"); }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_on() {
        let f = Flags { rfc_vectors: true, skew_window: true, replay_store: true, captcha_bind: true, rate_lockout: true, accessible_alt: true };
        assert!(gate(f));
        assert!(missing(f).is_empty());
    }
    #[test]
    fn partial() {
        let f = Flags { rfc_vectors: true, ..Flags::default() };
        assert!(!gate(f));
        assert!(missing(f).contains(&"replay_store"));
    }
}

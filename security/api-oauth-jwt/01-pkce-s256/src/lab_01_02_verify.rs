//! Lab 01-02 — Verify PKCE; reject plain when S256 required
//! Failure modes: pkce-mismatch · plain-when-s256 · empty-verifier · empty-challenge · unknown-method

use crate::lab_01_01_generate::s256_challenge;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeChallengeMethod {
    S256,
    Plain,
}

pub fn parse_method(s: &str) -> Result<CodeChallengeMethod, &'static str> {
    match s {
        "S256" => Ok(CodeChallengeMethod::S256),
        "plain" => Ok(CodeChallengeMethod::Plain),
        "" => Err("empty-method"),
        _ => Err("unknown-method"),
    }
}

/// Policy: when required is S256, plain is always rejected.
pub fn verify_pkce(
    verifier: &str,
    challenge: &str,
    method: CodeChallengeMethod,
    required: CodeChallengeMethod,
) -> Result<(), &'static str> {
    if verifier.is_empty() {
        return Err("empty-verifier");
    }
    if challenge.is_empty() {
        return Err("empty-challenge");
    }
    if required == CodeChallengeMethod::S256 && method == CodeChallengeMethod::Plain {
        return Err("plain-when-s256");
    }
    match method {
        CodeChallengeMethod::S256 => {
            let expected = s256_challenge(verifier)?;
            if expected != challenge {
                return Err("pkce-mismatch");
            }
            Ok(())
        }
        CodeChallengeMethod::Plain => {
            if verifier != challenge {
                return Err("pkce-mismatch");
            }
            Ok(())
        }
    }
}

pub fn require_s256_only(
    verifier: &str,
    challenge: &str,
    method_str: &str,
) -> Result<(), &'static str> {
    let method = parse_method(method_str)?;
    verify_pkce(verifier, challenge, method, CodeChallengeMethod::S256)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_01_01_generate::generate_pair;

    #[test]
    fn accepts_matching_s256() {
        let pair = generate_pair(64).unwrap();
        assert!(require_s256_only(&pair.verifier, &pair.challenge, "S256").is_ok());
    }

    #[test]
    fn rejects_plain_when_s256_required() {
        let v = "a".repeat(43);
        assert_eq!(
            require_s256_only(&v, &v, "plain"),
            Err("plain-when-s256")
        );
    }

    #[test]
    fn rejects_mismatch_and_empty() {
        let pair = generate_pair(64).unwrap();
        assert_eq!(
            require_s256_only(&pair.verifier, "wrong-challenge", "S256"),
            Err("pkce-mismatch")
        );
        assert_eq!(
            require_s256_only("", &pair.challenge, "S256"),
            Err("empty-verifier")
        );
        assert_eq!(
            require_s256_only(&pair.verifier, "", "S256"),
            Err("empty-challenge")
        );
        assert_eq!(parse_method("none"), Err("unknown-method"));
    }
}

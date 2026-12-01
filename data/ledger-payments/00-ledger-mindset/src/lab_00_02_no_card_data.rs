//! Lab 00-02 — never store PAN / raw card data
//!
//! **WHY:** Ledger and payment metadata must never persist primary account
//! numbers (PAN), CVV, or track data. Detection must fail closed before write.
//! **WORKED EXAMPLE:** `"token:tok_abc"` passes; `"4111111111111111"` and
//! `"cvv:123"` are rejected as CardDataForbidden.
//! **HARD MODE:** Wipe; rebuild `scrub_or_reject` digit Luhn-ish length check.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardDataErr {
    PanLikeDigits,
    CvvHint,
    TrackDataHint,
    EmptyField,
}

/// True when a digit run looks like a card PAN (13–19 contiguous digits).
pub fn looks_like_pan(s: &str) -> bool {
    let mut run = 0usize;
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            run += 1;
            if run >= 13 {
                return true;
            }
        } else if ch == ' ' || ch == '-' {
            // allow common separators inside a PAN attempt
            continue;
        } else {
            run = 0;
        }
    }
    false
}

fn lower_contains(hay: &str, needle: &str) -> bool {
    hay.to_ascii_lowercase().contains(needle)
}

/// Scrub/validate a metadata field destined for durable storage.
/// Accepts opaque tokens and references; rejects PAN-like and CVV/track hints.
pub fn scrub_or_reject(field: &str) -> Result<String, CardDataErr> {
    let trimmed = field.trim();
    if trimmed.is_empty() {
        return Err(CardDataErr::EmptyField);
    }
    if looks_like_pan(trimmed) {
        return Err(CardDataErr::PanLikeDigits);
    }
    if lower_contains(trimmed, "cvv")
        || lower_contains(trimmed, "cvc")
        || lower_contains(trimmed, "cid")
    {
        return Err(CardDataErr::CvvHint);
    }
    if lower_contains(trimmed, "%b") || lower_contains(trimmed, ";") && trimmed.contains('=') {
        return Err(CardDataErr::TrackDataHint);
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_opaque_token() {
        assert_eq!(
            scrub_or_reject("pm_token_9f3a").unwrap(),
            "pm_token_9f3a"
        );
        assert!(!looks_like_pan("acct_ref_42"));
    }

    #[test]
    fn rejects_pan_like_digits() {
        assert!(matches!(
            scrub_or_reject("4111111111111111"),
            Err(CardDataErr::PanLikeDigits)
        ));
        assert!(matches!(
            scrub_or_reject("4111-1111-1111-1111"),
            Err(CardDataErr::PanLikeDigits)
        ));
    }

    #[test]
    fn rejects_cvv_hint() {
        assert!(matches!(
            scrub_or_reject("cvv:123"),
            Err(CardDataErr::CvvHint)
        ));
    }
}

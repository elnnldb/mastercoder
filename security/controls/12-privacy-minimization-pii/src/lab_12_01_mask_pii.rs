//! Lab 12-01 — Mask PII fields
//!
//! **WHY:** Minimize exposure — show only what UX needs.
//! **WORKED EXAMPLE:** email a***@example.com; phone ***-***-1234.
//! **HARD MODE:** Rebuild maskers.
//! DEFENSIVE ONLY.

pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        None => "***".into(),
        Some(("", domain)) => format!("***@{domain}"),
        Some((local, domain)) => format!("{}***@{domain}", &local[..1]),
    }
}

pub fn mask_phone(phone: &str) -> String {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    let last4 = if digits.len() >= 4 {
        &digits[digits.len() - 4..]
    } else {
        &digits
    };
    format!("***-***-{last4}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask() {
        assert_eq!(mask_email("alice@example.com"), "a***@example.com");
        assert_eq!(mask_phone("+1 (555) 123-9876"), "***-***-9876");
    }
}

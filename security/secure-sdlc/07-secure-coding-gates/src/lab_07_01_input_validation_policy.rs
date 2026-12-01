//! Lab 07-01 — Input validation policy engine
//!
//! **WHY:** Secure coding gates enforce typed policies on untrusted fields.
//! **WORKED EXAMPLE:** email must match pattern; age must be in range.
//! **HARD MODE:** Rebuild evaluate from Policy enum alone.
//! DEFENSIVE ONLY — fail closed.

#[derive(Debug, Clone)]
pub enum Policy {
    MaxLen(usize),
    Regex(&'static str),
    IntRange { min: i64, max: i64 },
    Allowlist(&'static [&'static str]),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub field: String,
    pub reason: String,
}

pub fn check(field: &str, value: &str, policy: &Policy) -> Option<Violation> {
    let bad = |reason: &str| {
        Some(Violation {
            field: field.into(),
            reason: reason.into(),
        })
    };
    match policy {
        Policy::MaxLen(n) if value.len() > *n => bad("max_len"),
        Policy::Regex(pat) => {
            let re = regex::Regex::new(pat).ok()?;
            if !re.is_match(value) {
                bad("regex")
            } else {
                None
            }
        }
        Policy::IntRange { min, max } => match value.parse::<i64>() {
            Ok(v) if v >= *min && v <= *max => None,
            _ => bad("int_range"),
        },
        Policy::Allowlist(allowed) => {
            if allowed.contains(&value) {
                None
            } else {
                bad("allowlist")
            }
        }
        _ => None,
    }
}

pub fn validate(fields: &[(&str, &str, Policy)]) -> Vec<Violation> {
    fields
        .iter()
        .filter_map(|(f, v, p)| check(f, v, p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_and_role() {
        let v = validate(&[
            ("email", "a@b.co", Policy::Regex(r"^[^@]+@[^@]+\.[^@]+$")),
            ("role", "admin", Policy::Allowlist(&["user", "admin"])),
            ("age", "30", Policy::IntRange { min: 0, max: 120 }),
        ]);
        assert!(v.is_empty());
    }

    #[test]
    fn rejects_bad() {
        let long = "x".repeat(100);
        let v = validate(&[
            ("name", long.as_str(), Policy::MaxLen(32)),
            ("role", "root", Policy::Allowlist(&["user", "admin"])),
        ]);
        assert_eq!(v.len(), 2);
        assert!(v.iter().any(|x| x.reason == "max_len"));
        assert!(v.iter().any(|x| x.reason == "allowlist"));
    }
}

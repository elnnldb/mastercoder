//! Lab 10-01 — Abuse-case catalog (data, not exploits)
//!
//! **WHY:** Abuse cases are structured review questions for design — not attack scripts.
//! **WORKED EXAMPLE:** catalog of business-logic abuse cases with control hints.
//! **HARD MODE:** Wipe; rebuild catalog + filter by feature.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbuseCase {
    pub id: String,
    pub feature: String,
    pub description: String,
    pub control_hint: String,
}

pub fn catalog() -> Vec<AbuseCase> {
    vec![
        AbuseCase {
            id: "BL-01".into(),
            feature: "checkout".into(),
            description: "Apply the same discount coupon more than once".into(),
            control_hint: "Coupon redemption must be single-use and server-enforced".into(),
        },
        AbuseCase {
            id: "BL-02".into(),
            feature: "checkout".into(),
            description: "Change item price client-side before payment".into(),
            control_hint: "Price must be recomputed server-side from catalog ids".into(),
        },
        AbuseCase {
            id: "BL-03".into(),
            feature: "transfers".into(),
            description: "Transfer negative amounts to credit self".into(),
            control_hint: "Amount must be > 0; balances updated atomically".into(),
        },
        AbuseCase {
            id: "BL-04".into(),
            feature: "invites".into(),
            description: "Invite storms to exhaust seat quotas".into(),
            control_hint: "Rate-limit invites; enforce org seat caps server-side".into(),
        },
    ]
}

pub fn by_feature(feature: &str) -> Vec<AbuseCase> {
    catalog()
        .into_iter()
        .filter(|c| c.feature == feature)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_cases() {
        let c = by_feature("checkout");
        assert_eq!(c.len(), 2);
        assert!(c.iter().all(|x| !x.control_hint.is_empty()));
    }

    #[test]
    fn catalog_size() {
        assert_eq!(catalog().len(), 4);
    }
}

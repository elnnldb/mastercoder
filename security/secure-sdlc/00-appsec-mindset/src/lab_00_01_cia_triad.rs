//! Lab 00-01 — CIA triad classify assets
//!
//! **WHY:** AppSec starts with Confidentiality / Integrity / Availability goals per asset.
//! **WORKED EXAMPLE:** session_token needs all three; public_faq needs integrity + availability.
//! **HARD MODE:** Wipe; rebuild classifier from asset names alone.
//! DEFENSIVE ONLY — Secure SDLC mindset.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cia {
    pub confidentiality: bool,
    pub integrity: bool,
    pub availability: bool,
}

#[derive(Debug, Clone)]
pub struct Asset {
    pub name: &'static str,
    pub cia: Cia,
}

pub fn classify(name: &str) -> Cia {
    match name {
        "session_token" | "password_verifier" | "customer_pii" => Cia {
            confidentiality: true,
            integrity: true,
            availability: true,
        },
        "public_faq" | "marketing_banner" => Cia {
            confidentiality: false,
            integrity: true,
            availability: true,
        },
        "audit_log" => Cia {
            confidentiality: true,
            integrity: true,
            availability: false,
        },
        _ => Cia {
            confidentiality: true,
            integrity: true,
            availability: true,
        },
    }
}

pub fn inventory() -> Vec<Asset> {
    ["session_token", "public_faq", "audit_log", "customer_pii"]
        .into_iter()
        .map(|name| Asset {
            name,
            cia: classify(name),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_needs_all() {
        let c = classify("session_token");
        assert!(c.confidentiality && c.integrity && c.availability);
    }

    #[test]
    fn public_faq_no_c() {
        let c = classify("public_faq");
        assert!(!c.confidentiality);
        assert!(c.integrity && c.availability);
    }

    #[test]
    fn inventory_covers_assets() {
        let names: Vec<_> = inventory().iter().map(|a| a.name).collect();
        assert!(names.contains(&"customer_pii"));
        assert!(names.contains(&"audit_log"));
    }
}

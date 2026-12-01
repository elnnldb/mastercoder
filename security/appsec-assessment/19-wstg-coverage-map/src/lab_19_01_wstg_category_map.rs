//! Lab 19-01 — WSTG category → catalog / module map
//!
//! **WHY:** Methodology coverage is auditable when WSTG categories link to concrete catalog rows.
//! **WORKED EXAMPLE:** ten high-level WSTG areas mapped to module ids + mechanism ids.
//! **HARD MODE:** Wipe; rebuild WSTG → coverage map.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WstgCategory {
    InfoGathering,
    Configuration,
    IdentityManagement,
    Authentication,
    Authorization,
    SessionManagement,
    InputValidation,
    ErrorHandling,
    Cryptography,
    BusinessLogic,
    ClientSide,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageLink {
    pub category: WstgCategory,
    pub wstg_label: &'static str,
    pub modules: &'static [&'static str],
    pub catalog_ids: &'static [&'static str],
    /// False when this track intentionally under-covers the category.
    pub covered: bool,
}

pub fn wstg_coverage_map() -> Vec<CoverageLink> {
    vec![
        CoverageLink {
            category: WstgCategory::InfoGathering,
            wstg_label: "Information Gathering",
            modules: &["03-recon-inventory", "01-scoping-assets"],
            catalog_ids: &[],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::Configuration,
            wstg_label: "Configuration and Deployment Management",
            modules: &["06-http-fixture-review", "16-vuln-catalog-core"],
            catalog_ids: &["sec-headers-misconfig", "xxe"],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::IdentityManagement,
            wstg_label: "Identity Management",
            modules: &["17-vuln-catalog-auth-session"],
            catalog_ids: &["authn-user-enum", "authn-weak-credentials"],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::Authentication,
            wstg_label: "Authentication Testing",
            modules: &["17-vuln-catalog-auth-session", "09-session-token-hygiene"],
            catalog_ids: &[
                "authn-no-lockout",
                "cred-stuffing-awareness",
                "password-storage-failure",
            ],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::Authorization,
            wstg_label: "Authorization Testing",
            modules: &[
                "07-authz-gap-analysis",
                "16-vuln-catalog-core",
                "18-vuln-catalog-api-cloud",
            ],
            catalog_ids: &["idor-bola", "api-bola", "api-bfla", "mass-assignment"],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::SessionManagement,
            wstg_label: "Session Management Testing",
            modules: &["09-session-token-hygiene", "17-vuln-catalog-auth-session"],
            catalog_ids: &["csrf"],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::InputValidation,
            wstg_label: "Input Validation Testing",
            modules: &["08-input-handling-review", "16-vuln-catalog-core"],
            catalog_ids: &[
                "inj-sql",
                "inj-command",
                "inj-ldap",
                "inj-template",
                "xss-reflected",
                "xss-stored",
                "xss-dom",
                "path-traversal",
                "open-redirect",
                "insecure-deser",
                "ssrf",
            ],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::ErrorHandling,
            wstg_label: "Error Handling",
            modules: &["13-report-writing"],
            catalog_ids: &[],
            // Intentionally thin: no dedicated error-leak catalog module yet.
            covered: false,
        },
        CoverageLink {
            category: WstgCategory::Cryptography,
            wstg_label: "Cryptography",
            modules: &["17-vuln-catalog-auth-session", "18-vuln-catalog-api-cloud"],
            catalog_ids: &["password-storage-failure"],
            // Partial: JWT checklist exists; deep crypto lives in companion tracks.
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::BusinessLogic,
            wstg_label: "Business Logic Testing",
            modules: &["10-business-logic-abuse-cases"],
            catalog_ids: &[],
            covered: true,
        },
        CoverageLink {
            category: WstgCategory::ClientSide,
            wstg_label: "Client-side Testing",
            modules: &["16-vuln-catalog-core", "08-input-handling-review"],
            catalog_ids: &["xss-dom"],
            // Partial vs full WSTG client chapter (storage, CORS deep dive elsewhere).
            covered: true,
        },
    ]
}

pub fn by_category(cat: WstgCategory) -> Option<CoverageLink> {
    wstg_coverage_map()
        .into_iter()
        .find(|l| l.category == cat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eleven_wstg_areas() {
        assert_eq!(wstg_coverage_map().len(), 11);
    }

    #[test]
    fn input_maps_to_injection_catalog() {
        let link = by_category(WstgCategory::InputValidation).unwrap();
        assert!(link.catalog_ids.contains(&"inj-sql"));
        assert!(link.modules.iter().any(|m| m.contains("16-vuln")));
        assert!(link.covered);
    }

    #[test]
    fn error_handling_marked_gap() {
        let link = by_category(WstgCategory::ErrorHandling).unwrap();
        assert!(!link.covered);
    }

    #[test]
    fn authz_includes_api_catalog() {
        let link = by_category(WstgCategory::Authorization).unwrap();
        assert!(link.catalog_ids.contains(&"api-bfla"));
    }
}

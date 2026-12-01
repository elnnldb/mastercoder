//! Lab 00-02 — Stable surface inventory
//!
//! **WHY:** Consumers depend on what you *export*, not what lives in `src/`.
//! Inventory the public surface so SemVer and docs have a concrete checklist.
//! **WORKED EXAMPLE:** mark items public/sealed/internal; compute surface size.
//! **HARD MODE:** rebuild; explain why sealed ≠ private.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Sealed,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiItem {
    pub path: String,
    pub visibility: Visibility,
}

pub fn stable_surface(items: &[ApiItem]) -> Vec<&ApiItem> {
    items
        .iter()
        .filter(|i| matches!(i.visibility, Visibility::Public | Visibility::Sealed))
        .collect()
}

pub fn surface_size(items: &[ApiItem]) -> usize {
    stable_surface(items).len()
}

pub fn inventory_report(items: &[ApiItem]) -> String {
    let pub_n = items.iter().filter(|i| i.visibility == Visibility::Public).count();
    let sealed_n = items.iter().filter(|i| i.visibility == Visibility::Sealed).count();
    let int_n = items.iter().filter(|i| i.visibility == Visibility::Internal).count();
    format!(
        "public={pub_n} sealed={sealed_n} internal={int_n} stable={}",
        surface_size(items)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<ApiItem> {
        vec![
            ApiItem { path: "Client".into(), visibility: Visibility::Public },
            ApiItem { path: "Error".into(), visibility: Visibility::Sealed },
            ApiItem { path: "internal::http".into(), visibility: Visibility::Internal },
            ApiItem { path: "Config".into(), visibility: Visibility::Public },
        ]
    }

    #[test]
    fn stable_excludes_internal() {
        let items = sample();
        assert_eq!(surface_size(&items), 3);
        assert!(stable_surface(&items)
            .iter()
            .all(|i| i.visibility != Visibility::Internal));
    }

    #[test]
    fn report_counts() {
        assert_eq!(
            inventory_report(&sample()),
            "public=2 sealed=1 internal=1 stable=3"
        );
    }
}

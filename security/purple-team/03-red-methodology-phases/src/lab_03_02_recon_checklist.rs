//! Lab 03-02 — Authorized recon checklist (no exploits)
//!
//! **WHY:** Intelligence gathering is scoping + OSINT hygiene — never compromise steps.
//! **WORKED EXAMPLE:** Checklist items must be in-scope and non-intrusive.
//! **HARD MODE:** Wipe; rebuild checklist validation.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconItem {
    pub name: String,
    pub in_scope: bool,
    pub intrusive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconReject {
    OutOfScope,
    IntrusiveForbidden,
}

/// Authorized recon in this track: in-scope AND non-intrusive only.
pub fn accept_recon_item(item: &ReconItem) -> Result<(), ReconReject> {
    if !item.in_scope {
        return Err(ReconReject::OutOfScope);
    }
    if item.intrusive {
        return Err(ReconReject::IntrusiveForbidden);
    }
    Ok(())
}

pub fn checklist_ready(items: &[ReconItem]) -> bool {
    !items.is_empty() && items.iter().all(|i| accept_recon_item(i).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_passive_in_scope() {
        let i = ReconItem {
            name: "public DNS inventory".into(),
            in_scope: true,
            intrusive: false,
        };
        assert_eq!(accept_recon_item(&i), Ok(()));
    }

    #[test]
    fn rejects_intrusive_and_oos() {
        assert_eq!(
            accept_recon_item(&ReconItem {
                name: "x".into(),
                in_scope: false,
                intrusive: false,
            }),
            Err(ReconReject::OutOfScope)
        );
        assert_eq!(
            accept_recon_item(&ReconItem {
                name: "x".into(),
                in_scope: true,
                intrusive: true,
            }),
            Err(ReconReject::IntrusiveForbidden)
        );
    }

    #[test]
    fn ready_requires_all_ok() {
        let items = vec![ReconItem {
            name: "WHOIS".into(),
            in_scope: true,
            intrusive: false,
        }];
        assert!(checklist_ready(&items));
        assert!(!checklist_ready(&[]));
    }
}

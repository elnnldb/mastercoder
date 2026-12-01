//! Lab 00-01 — No production PII in training datasets
//!
//! **WHY:** Shipping a model trained on prod PII creates irreversible leakage risk.
//! **WORKED EXAMPLE:** A dataset manifest is accepted only when `has_prod_pii` is false
//! and a license/source attestation is present.
//! **HARD MODE:** Wipe; rebuild DatasetGate with typed deny reasons.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetManifest {
    pub name: String,
    pub row_count: usize,
    pub has_prod_pii: bool,
    pub licensed: bool,
    pub synthetic_ok: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatasetDeny {
    EmptyName,
    EmptyRows,
    ProdPiiPresent,
    Unlicensed,
}

/// Fail-closed gate: reject empty, unlicensed, or prod-PII datasets.
pub fn validate_dataset(m: &DatasetManifest) -> Result<(), DatasetDeny> {
    if m.name.trim().is_empty() {
        return Err(DatasetDeny::EmptyName);
    }
    if m.row_count == 0 {
        return Err(DatasetDeny::EmptyRows);
    }
    if m.has_prod_pii {
        return Err(DatasetDeny::ProdPiiPresent);
    }
    if !m.licensed && !m.synthetic_ok {
        return Err(DatasetDeny::Unlicensed);
    }
    Ok(())
}

pub fn dataset_ok(has_pii: bool, licensed: bool) -> bool {
    validate_dataset(&DatasetManifest {
        name: "toy".into(),
        row_count: 1,
        has_prod_pii: has_pii,
        licensed,
        synthetic_ok: false,
    })
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_licensed_non_pii() {
        let m = DatasetManifest {
            name: "synth-faces-v1".into(),
            row_count: 1000,
            has_prod_pii: false,
            licensed: true,
            synthetic_ok: false,
        };
        assert!(validate_dataset(&m).is_ok());
        assert!(dataset_ok(false, true));
    }

    #[test]
    fn rejects_prod_pii_even_if_licensed() {
        let m = DatasetManifest {
            name: "crm-export".into(),
            row_count: 50,
            has_prod_pii: true,
            licensed: true,
            synthetic_ok: false,
        };
        assert_eq!(validate_dataset(&m), Err(DatasetDeny::ProdPiiPresent));
        assert!(!dataset_ok(true, true));
    }

    #[test]
    fn rejects_empty_and_unlicensed() {
        let empty = DatasetManifest {
            name: "".into(),
            row_count: 10,
            has_prod_pii: false,
            licensed: true,
            synthetic_ok: false,
        };
        assert_eq!(validate_dataset(&empty), Err(DatasetDeny::EmptyName));
        let bare = DatasetManifest {
            name: "scraped".into(),
            row_count: 10,
            has_prod_pii: false,
            licensed: false,
            synthetic_ok: false,
        };
        assert_eq!(validate_dataset(&bare), Err(DatasetDeny::Unlicensed));
    }
}

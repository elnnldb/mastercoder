//! Lab 01-01 — Dataset license record
//!
//! **WHY:** Training without recorded license/provenance is an IP compliance failure.
//! **WORKED EXAMPLE:** Structured DatasetRecord with SPDX id + source URI + train flag.
//! **HARD MODE:** Wipe; rebuild DatasetRecord + validate_record.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetRecord {
    pub name: String,
    pub spdx_license_id: String,
    pub source_uri: String,
    pub allows_training: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordError {
    EmptyName,
    EmptyLicense,
    EmptySource,
}

pub fn validate_record(r: &DatasetRecord) -> Result<(), RecordError> {
    if r.name.trim().is_empty() {
        return Err(RecordError::EmptyName);
    }
    if r.spdx_license_id.trim().is_empty() {
        return Err(RecordError::EmptyLicense);
    }
    if r.source_uri.trim().is_empty() {
        return Err(RecordError::EmptySource);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_record() {
        let r = DatasetRecord {
            name: "synth-a".into(),
            spdx_license_id: "CC0-1.0".into(),
            source_uri: "https://example.test/a".into(),
            allows_training: true,
        };
        assert!(validate_record(&r).is_ok());
    }

    #[test]
    fn missing_fields_fail() {
        let r = DatasetRecord {
            name: "".into(),
            spdx_license_id: "MIT".into(),
            source_uri: "u".into(),
            allows_training: false,
        };
        assert_eq!(validate_record(&r), Err(RecordError::EmptyName));
    }
}

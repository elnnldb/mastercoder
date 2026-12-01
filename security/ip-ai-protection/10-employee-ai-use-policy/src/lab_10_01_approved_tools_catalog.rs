//! Lab 10-01 — Approved tools catalog
//!
//! **WHY:** Employee AI use needs an explicit approved-tool catalog.
//! **WORKED EXAMPLE:** Catalog lookup by tool id → Approved / Unknown.
//! **HARD MODE:** Wipe; rebuild ToolStatus + catalog_status.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolStatus {
    Approved,
    Unknown,
}

pub fn catalog_status(tool_id: &str, approved: &[&str]) -> ToolStatus {
    if tool_id.is_empty() {
        return ToolStatus::Unknown;
    }
    if approved.iter().any(|a| *a == tool_id) {
        ToolStatus::Approved
    } else {
        ToolStatus::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog() {
        let a = ["corp-copilot", "corp-rag"];
        assert_eq!(catalog_status("corp-copilot", &a), ToolStatus::Approved);
        assert_eq!(catalog_status("random-gpt", &a), ToolStatus::Unknown);
        assert_eq!(catalog_status("", &a), ToolStatus::Unknown);
    }
}

//! Lab 09-01 — Emit components[]
//!
//! **WHY:** CycloneDX-style SBOM is the exchange format for SCA inventory.
//! **WORKED EXAMPLE:** Emit minimal JSON object lines for name/version/purl.
//! **HARD MODE:** Wipe; rebuild Component + emit_component_json.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: minimal components[] sketch — not full CycloneDX schema.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub name: String,
    pub version: String,
    pub purl: String,
}

pub fn emit_component_json(c: &Component) -> String {
    format!(
        "{{\"name\":\"{}\",\"version\":\"{}\",\"purl\":\"{}\"}}",
        c.name, c.version, c.purl
    )
}

pub fn emit_components(cs: &[Component]) -> String {
    let parts: Vec<_> = cs.iter().map(emit_component_json).collect();
    format!("[{}]", parts.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_array() {
        let cs = [Component {
            name: "serde".into(),
            version: "1.0.0".into(),
            purl: "pkg:cargo/serde@1.0.0".into(),
        }];
        let s = emit_components(&cs);
        assert!(s.starts_with('['));
        assert!(s.contains("\"name\":\"serde\""));
        assert!(s.contains("pkg:cargo/serde@1.0.0"));
    }
}

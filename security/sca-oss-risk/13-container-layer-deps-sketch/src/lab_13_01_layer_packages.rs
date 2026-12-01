//! Lab 13-01 — Layer → packages
//!
//! **WHY:** Container SCA inventories packages per image layer.
//! **WORKED EXAMPLE:** Synthetic layer text lines `name@version` → list.
//! **HARD MODE:** Wipe; rebuild LayerPkg + parse_layer.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: synthetic layer blob — not a real image unpacker.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerPkg {
    pub name: String,
    pub version: String,
}

pub fn parse_layer(blob: &str) -> Vec<LayerPkg> {
    blob.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (n, v) = line.split_once('@')?;
            if n.is_empty() || v.is_empty() {
                return None;
            }
            Some(LayerPkg {
                name: n.to_string(),
                version: v.to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lines() {
        let blob = "# comment\ncurl@7.88.0\nopenssl@3.0.0\n";
        let pkgs = parse_layer(blob);
        assert_eq!(pkgs.len(), 2);
        assert_eq!(pkgs[0].name, "curl");
        assert_eq!(pkgs[1].version, "3.0.0");
    }
}

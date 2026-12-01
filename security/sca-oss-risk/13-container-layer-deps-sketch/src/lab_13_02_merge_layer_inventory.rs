//! Lab 13-02 — Merge layer inventory
//!
//! **WHY:** Final image inventory is the union of layers (last wins on name).
//! **WORKED EXAMPLE:** Merge LayerPkg lists; later layer overwrites same name.
//! **HARD MODE:** Wipe; rebuild merge_layers.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use crate::lab_13_01_layer_packages::LayerPkg;
use std::collections::BTreeMap;

pub fn merge_layers(layers: &[Vec<LayerPkg>]) -> Vec<LayerPkg> {
    let mut map = BTreeMap::new();
    for layer in layers {
        for p in layer {
            map.insert(p.name.clone(), p.version.clone());
        }
    }
    map.into_iter()
        .map(|(name, version)| LayerPkg { name, version })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_wins_and_dedupes() {
        let l0 = vec![LayerPkg {
            name: "curl".into(),
            version: "7.0.0".into(),
        }];
        let l1 = vec![
            LayerPkg {
                name: "curl".into(),
                version: "7.88.0".into(),
            },
            LayerPkg {
                name: "bash".into(),
                version: "5.2".into(),
            },
        ];
        let m = merge_layers(&[l0, l1]);
        assert_eq!(m.len(), 2);
        let curl = m.iter().find(|p| p.name == "curl").unwrap();
        assert_eq!(curl.version, "7.88.0");
    }
}

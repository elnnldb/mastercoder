//! Lab 15-02 — Plugin → artifact kind map
//!
//! **WHY:** Reports cite which artifact class a plugin yields.
//! **HARD MODE:** Map plugin names to ArtifactKind.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_15_01_plugin_catalog::find_plugin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    Process,
    Network,
    File,
    CommandLine,
    Unknown,
}

pub fn artifact_kind_for(plugin: &str) -> ArtifactKind {
    if find_plugin(plugin).is_none() {
        return ArtifactKind::Unknown;
    }
    match plugin {
        "pslist" | "pstree" => ArtifactKind::Process,
        "netscan" => ArtifactKind::Network,
        "filescan" => ArtifactKind::File,
        "cmdline" => ArtifactKind::CommandLine,
        _ => ArtifactKind::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps() {
        assert_eq!(artifact_kind_for("netscan"), ArtifactKind::Network);
        assert_eq!(artifact_kind_for("pslist"), ArtifactKind::Process);
        assert_eq!(artifact_kind_for("nope"), ArtifactKind::Unknown);
    }
}

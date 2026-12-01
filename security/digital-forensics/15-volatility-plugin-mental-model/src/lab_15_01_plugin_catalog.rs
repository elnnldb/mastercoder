//! Lab 15-01 — Volatility-like plugin name catalog
//!
//! **WHY:** Mental model: plugin names map to analysis jobs, not live malware.
//! **HARD MODE:** Catalog lookup by name.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plugin {
    pub name: &'static str,
    pub summary: &'static str,
}

pub const PLUGINS: &[Plugin] = &[
    Plugin { name: "pslist", summary: "process list" },
    Plugin { name: "pstree", summary: "process tree" },
    Plugin { name: "netscan", summary: "network connections" },
    Plugin { name: "filescan", summary: "file object scan" },
    Plugin { name: "cmdline", summary: "process command lines" },
];

pub fn find_plugin(name: &str) -> Option<&'static Plugin> {
    PLUGINS.iter().find(|p| p.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog() {
        assert_eq!(find_plugin("pslist").unwrap().summary, "process list");
        assert!(find_plugin("exploit").is_none());
    }
}

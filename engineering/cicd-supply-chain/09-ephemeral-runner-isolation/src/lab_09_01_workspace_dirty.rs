//! Lab 09-01 — workspace dirty
//!
//! **WHY:** Ephemeral runners must not reuse dirty workspaces.
//! **WORKED EXAMPLE:** Detect leftover files as dirty.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub files: Vec<String>,
}

pub fn is_dirty(ws: &Workspace) -> bool {
    !ws.files.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_clean() {
        assert!(!is_dirty(&Workspace { files: vec![] }));
    }

    #[test]
    fn leftover_dirty() {
        assert!(is_dirty(&Workspace {
            files: vec![".cache/x".into()],
        }));
    }
}


//! Lab 14-01 — AI-assisted file flag
//!
//! **WHY:** AI-generated code raises OSS provenance / SCA risk (see ip-ai-protection).
//! **WORKED EXAMPLE:** Metadata ai_assisted=true → flagged path.
//! **HARD MODE:** Wipe; rebuild FileMeta + is_ai_assisted.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMeta {
    pub path: String,
    pub ai_assisted: bool,
}

pub fn is_ai_assisted(meta: &FileMeta) -> bool {
    meta.ai_assisted
}

pub fn flag_paths(files: &[FileMeta]) -> Vec<&str> {
    files
        .iter()
        .filter(|f| f.ai_assisted)
        .map(|f| f.path.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_ai_files() {
        let files = [
            FileMeta {
                path: "src/a.rs".into(),
                ai_assisted: true,
            },
            FileMeta {
                path: "src/b.rs".into(),
                ai_assisted: false,
            },
        ];
        assert!(is_ai_assisted(&files[0]));
        assert_eq!(flag_paths(&files), vec!["src/a.rs"]);
    }
}

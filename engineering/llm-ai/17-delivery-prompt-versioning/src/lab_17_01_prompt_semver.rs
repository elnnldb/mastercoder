//! Lab 17-01 — Prompt id + semver
//!
//! **WHY:** Prompt registry versions prompts like code (id + SemVer).
//! **WORKED EXAMPLE:** PromptVersion parse / bump patch.
//! **HARD MODE:** Wipe; rebuild SemVer helpers.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptRef {
    pub id: String,
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

pub fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some((parts[0].parse().ok()?, parts[1].parse().ok()?, parts[2].parse().ok()?))
}

pub fn prompt_ref(id: &str, version: &str) -> Option<PromptRef> {
    let (major, minor, patch) = parse_semver(version)?;
    Some(PromptRef {
        id: id.into(),
        major,
        minor,
        patch,
    })
}

pub fn bump_patch(p: &PromptRef) -> PromptRef {
    PromptRef {
        id: p.id.clone(),
        major: p.major,
        minor: p.minor,
        patch: p.patch + 1,
    }
}

pub fn version_string(p: &PromptRef) -> String {
    format!("{}.{}.{}", p.major, p.minor, p.patch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_bump() {
        let p = prompt_ref("support.reply", "1.2.3").unwrap();
        assert_eq!(p.id, "support.reply");
        let b = bump_patch(&p);
        assert_eq!(version_string(&b), "1.2.4");
    }

    #[test]
    fn bad_semver() {
        assert!(prompt_ref("x", "1.2").is_none());
    }
}

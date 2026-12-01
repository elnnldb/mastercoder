//! Lab 01-01 — Requirement parse
//!
//! **WHY:** Vague reqs become thrash. Parse SHALL/SHOULD/MAY into structured items.
//! **WORKED EXAMPLE:** "The system SHALL reject unsigned payloads." → MUST.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Must,
    Should,
    May,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub text: String,
    pub priority: Priority,
}

fn map_kw(kw: &str) -> Option<Priority> {
    match kw.to_ascii_lowercase().as_str() {
        "shall" | "must" => Some(Priority::Must),
        "should" => Some(Priority::Should),
        "may" => Some(Priority::May),
        _ => None,
    }
}

pub fn parse_requirement(line: &str) -> Result<Requirement, &'static str> {
    let upper = line.to_ascii_uppercase();
    for kw in ["SHALL", "MUST", "SHOULD", "MAY"] {
        // word-boundary-ish search
        if let Some(idx) = upper.find(kw) {
            let before_ok = idx == 0 || !upper.as_bytes()[idx - 1].is_ascii_alphanumeric();
            let after = idx + kw.len();
            let after_ok = after >= upper.len() || !upper.as_bytes()[after].is_ascii_alphanumeric();
            if before_ok && after_ok {
                let p = map_kw(kw).ok_or("bad kw")?;
                return Ok(Requirement {
                    text: line.trim().to_string(),
                    priority: p,
                });
            }
        }
    }
    Err("no priority keyword")
}

pub fn must_requirements(lines: &[&str]) -> Vec<Requirement> {
    lines
        .iter()
        .filter_map(|l| parse_requirement(l).ok())
        .filter(|r| r.priority == Priority::Must)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shall_is_must() {
        let r = parse_requirement("The system SHALL reject unsigned payloads.").unwrap();
        assert_eq!(r.priority, Priority::Must);
    }

    #[test]
    fn filter_must() {
        let lines = [
            "Service MUST log request ids.",
            "UI SHOULD animate transitions.",
            "Docs MAY include diagrams.",
        ];
        let musts = must_requirements(&lines);
        assert_eq!(musts.len(), 1);
        assert!(musts[0].text.contains("log request"));
    }
}

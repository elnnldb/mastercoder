//! Lab 11-02 — MQTT topic allowlist
//!
//! **WHY:** Allowlists beat reactive filters — devices publish only approved topics.
//! **WORKED EXAMPLE:** sensors/x/temp allowed; admin/# denied.
//! **HARD MODE:** Wipe; combine with identity; teach topic ACLs.

pub struct TopicAllowlist {
    patterns: Vec<String>,
}

impl TopicAllowlist {
    pub fn new(patterns: Vec<&str>) -> Self {
        Self { patterns: patterns.into_iter().map(str::to_string).collect() }
    }
    pub fn allows(&self, topic: &str) -> bool {
        self.patterns.iter().any(|p| glob_match(p, topic))
    }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    // minimal fnmatch-style: * matches within one segment-ish / any run of non-/ or anything simple
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    fn rec(p: &[char], t: &[char]) -> bool {
        match (p.first(), t.first()) {
            (None, None) => true,
            (Some('*'), _) => {
                // * matches any run
                for i in 0..=t.len() {
                    if rec(&p[1..], &t[i..]) { return true; }
                }
                false
            }
            (Some(a), Some(b)) if a == b => rec(&p[1..], &t[1..]),
            _ => false,
        }
    }
    rec(&p, &t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowlist() {
        let a = TopicAllowlist::new(vec!["sensors/*/temp", "sensors/*/humidity"]);
        assert!(a.allows("sensors/line1/temp"));
        assert!(!a.allows("admin/shutdown"));
    }
}


//! Lab 15-01 — Platform capability
//!
//! **WHY:** Platforms productize paved roads. Capabilities have SLAs and owners.
//! **WORKED EXAMPLE:** catalog deploy/CI/secrets with maturity levels.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maturity { Experimental, Beta, Ga }

#[derive(Debug, Clone)]
pub struct Capability {
    pub name: String,
    pub owner: String,
    pub maturity: Maturity,
    pub slo: String,
}

pub fn ga_ready(caps: &[Capability]) -> Vec<&Capability> {
    caps.iter().filter(|c| c.maturity == Maturity::Ga).collect()
}

pub fn by_owner(caps: &[Capability], owner: &str) -> Vec<String> {
    let mut names: Vec<_> = caps
        .iter()
        .filter(|c| c.owner == owner)
        .map(|c| c.name.clone())
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps() {
        let caps = vec![
            Capability { name: "ci".into(), owner: "platform".into(), maturity: Maturity::Ga, slo: "99.9%".into() },
            Capability { name: "gpu-runners".into(), owner: "platform".into(), maturity: Maturity::Beta, slo: "99%".into() },
            Capability { name: "secrets".into(), owner: "security".into(), maturity: Maturity::Ga, slo: "99.99%".into() },
        ];
        assert_eq!(ga_ready(&caps).iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), vec!["ci", "secrets"]);
        assert_eq!(by_owner(&caps, "platform"), vec!["ci".to_string(), "gpu-runners".to_string()]);
    }
}

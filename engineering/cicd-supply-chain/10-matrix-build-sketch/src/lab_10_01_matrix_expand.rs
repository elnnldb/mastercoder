//! Lab 10-01 — matrix expand
//!
//! **WHY:** Matrix builds expand OS × arch into jobs.
//! **WORKED EXAMPLE:** Cartesian product.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub os: String,
    pub arch: String,
}

pub fn expand_matrix(oses: &[&str], arches: &[&str]) -> Vec<Job> {
    let mut out = Vec::new();
    for os in oses {
        for arch in arches {
            out.push(Job {
                os: (*os).into(),
                arch: (*arch).into(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product() {
        let jobs = expand_matrix(&["linux", "macos"], &["amd64", "arm64"]);
        assert_eq!(jobs.len(), 4);
        assert!(jobs.iter().any(|j| j.os == "macos" && j.arch == "arm64"));
    }
}


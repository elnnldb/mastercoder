//! Lab 10-02 — matrix jobs
//!
//! **WHY:** Each matrix cell becomes a named job id.
//! **WORKED EXAMPLE:** Format os-arch job names.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_10_01_matrix_expand::{expand_matrix, Job};

pub fn job_id(j: &Job) -> String {
    format!("{}-{}", j.os, j.arch)
}

pub fn job_ids(oses: &[&str], arches: &[&str]) -> Vec<String> {
    expand_matrix(oses, arches).iter().map(job_id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        let ids = job_ids(&["linux"], &["amd64", "arm64"]);
        assert_eq!(ids, vec!["linux-amd64".to_string(), "linux-arm64".to_string()]);
    }
}

